local chart_blocks = { "▁", "▂", "▃", "▄", "▅", "▆", "▇", "█" }

-- Draw a single-series bar chart as StyledText. Values are sampled or
-- stretched to `width` columns; `height` is the number of terminal rows.
function api.chart(options)
  assert(type(options) == "table", "chart expects a table")
  local values = options.values
  assert(type(values) == "table" and #values > 0, "chart values must be a non-empty table")

  local size = api.size()
  local height = math.floor(tonumber(options.height) or 6)
  height = math.max(1, height)
  local preview_width = tonumber(size.preview_width) or 0
  local width = tonumber(options.width)
  if width then
    width = math.floor(width)
  else
    width = math.min(#values, preview_width > 0 and preview_width or #values)
  end
  width = math.max(1, width)

  local low, high = options.min, options.max
  local minimum, maximum = math.huge, -math.huge
  for i = 1, #values do
    local value = tonumber(values[i])
    assert(value, "chart values must be numbers")
    minimum = math.min(minimum, value)
    maximum = math.max(maximum, value)
  end
  if low == nil then low = math.min(0, minimum) end
  if high == nil then high = math.max(0, maximum) end
  low, high = tonumber(low), tonumber(high)
  if low and high and high == low then high = low + 1 end
  assert(low and high and high > low, "chart needs max > min")
  local span = high - low

  local grid = {}
  for row = 1, height do
    grid[row] = {}
    for column = 1, width do
      grid[row][column] = " "
    end
  end
  for column = 1, width do
    local source = math.floor((column - 1) * #values / width) + 1
    source = math.min(#values, math.max(1, source))
    local value = math.min(high, math.max(low, tonumber(values[source])))
    local level = (value - low) / span * height
    local full = math.floor(level + 1e-9)
    local fraction = level - full
    for row = 1, height do
      local from_bottom = height - row + 1
      local cell = " "
      if from_bottom <= full then
        cell = "█"
      elseif from_bottom == full + 1 and fraction > 0 then
        local index = math.max(1, math.min(8, math.ceil(fraction * 8)))
        cell = chart_blocks[index]
      end
      grid[row][column] = cell
    end
  end

  local color = options.color or "accent"
  local lines = {}
  for row = 1, height do
    lines[row] = { spans = { { text = table.concat(grid[row]), fg = color } } }
  end
  return { lines = lines }
end
