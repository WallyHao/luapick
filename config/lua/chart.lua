-- Live CPU, memory and network history from /proc. j/k switches the series.
local HISTORY = 64
local state = { cursor = 1, last_time = os.time() }

local function read(path)
  local file = io.open(path, "r")
  if not file then return nil end
  local text = file:read("a")
  file:close()
  return text
end

local function cpu_times()
  local text = read("/proc/stat")
  local line = text and text:match("^cpu%s+([^\n]+)")
  if not line then return nil end
  local fields = {}
  for value in line:gmatch("%d+") do fields[#fields + 1] = tonumber(value) end
  local idle = (fields[4] or 0) + (fields[5] or 0)
  local total = 0
  for index = 1, 8 do total = total + (fields[index] or 0) end
  return total, idle
end

local function memory_percent()
  local text = read("/proc/meminfo")
  local total = text and tonumber(text:match("MemTotal:%s*(%d+)"))
  local available = text and tonumber(text:match("MemAvailable:%s*(%d+)"))
  if not total or not available or total == 0 then return nil end
  return (total - available) / total * 100
end

local function network_bytes()
  local text = read("/proc/net/dev")
  if not text then return nil end
  local total = 0
  for line in text:gmatch("[^\r\n]+") do
    local name, data = line:match("^%s*([^:]+):(.*)$")
    if name and name ~= "lo" then
      local fields = {}
      for value in data:gmatch("%d+") do fields[#fields + 1] = tonumber(value) end
      total = total + (fields[1] or 0) + (fields[9] or 0)
    end
  end
  return total
end

local function clamp(value, low, high) return math.min(high, math.max(low, value)) end

local series = {
  { label = "CPU", unit = "%", maximum = 100, values = {} },
  { label = "Memory", unit = "%", maximum = 100, values = {} },
  { label = "Network", unit = " KiB/s", maximum = nil, values = {} },
}

local present

local function push(item, value)
  local values = item.values
  values[#values + 1] = math.max(0, value)
  if #values > HISTORY then table.remove(values, 1) end
end

local function sample()
  local total, idle = cpu_times()
  local now = os.time()
  local elapsed = math.max(1, now - state.last_time)
  if total and state.last_cpu_total and total > state.last_cpu_total then
    local changed = total - state.last_cpu_total
    local slept = idle - state.last_cpu_idle
    push(series[1], clamp((1 - slept / changed) * 100, 0, 100))
  end
  state.last_cpu_total, state.last_cpu_idle = total or state.last_cpu_total, idle or state.last_cpu_idle
  state.last_time = now
  local memory = memory_percent()
  if memory then push(series[2], clamp(memory, 0, 100)) end
  local bytes = network_bytes()
  if bytes and state.last_bytes then
    push(series[3], clamp((bytes - state.last_bytes) / elapsed / 1024, 0, 1000000))
  end
  state.last_bytes = bytes or state.last_bytes
end

local function latest_text(item)
  local value = item.values[#item.values]
  if not value then return "collecting" end
  return string.format(value >= 100 and "%.0f%s" or "%.1f%s", value, item.unit)
end

local function panel(row)
  if #row.values == 0 then
    return { lines = { { text = "Collecting " .. row.label .. "…", fg = "muted" } } }
  end
  local size = api.size()
  local height = size.preview_height > 0 and math.max(1, size.preview_height - 1) or 7
  local width = size.preview_width > 0 and size.preview_width or #row.values
  local maximum = row.maximum
  if not maximum then
    maximum = 1
    for _, value in ipairs(row.values) do maximum = math.max(maximum, value) end
    maximum = maximum * 1.2
  end
  local chart = api.chart {
    values = row.values, height = height, width = width,
    min = 0, max = maximum, color = "accent",
  }
  table.insert(chart.lines, 1, { spans = {
    { text = string.format("%-8s", row.label), bold = true, fg = "accent" },
    { text = "  " .. latest_text(row), fg = "muted" },
  } })
  return chart
end

present = function()
  local rows = {}
  for index, item in ipairs(series) do
    rows[index] = {
      label = item.label, value = latest_text(item), values = item.values,
      unit = item.unit, maximum = item.maximum, result = item.label,
    }
  end
  local selected = rows[state.cursor] or rows[1]
  api.show {
    status = "system chart · live · j/k changes metric",
    layout = "above", cursor = state.cursor, rows = rows,
    panel = selected and panel(selected) or nil,
    bindings = { { keys = { "Enter" }, op = "run", label = "select metric" } },
    tick_ms = 1000,
    tick = function() sample(); present() end,
    focus = function(row, index) state.cursor = index; return panel(row) end,
  }
end

present()
