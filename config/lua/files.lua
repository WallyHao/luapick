-- Pick paths. Mark multiple files with Tab; h opens the parent directory.
-- Dotfiles are hidden by default; . toggles them.
local hidden = false

local function entries(path)
  local result = api.run { "find", "-H", path, "-mindepth", "1", "-maxdepth", "1", "-printf", "%f%Y\\0" }
  local rows = {}
  for entry in result.stdout:gmatch("([^%z]+)%z") do
    local name, directory = entry:sub(1, -2), entry:sub(-1) == "d"
    if hidden or name:sub(1, 1) ~= "." then
      local display = name:gsub("%c", "?") .. (directory and "/" or "")
      rows[#rows + 1] = {
        label = { text = display, underline = directory },
        result = (path == "/" and "" or path) .. "/" .. name,
        directory = directory,
      }
    end
  end
  table.sort(rows, function(a, b)
    if a.directory ~= b.directory then return a.directory end
    return a.label.text < b.label.text
  end)
  return rows, not result.ok and result.stderr or nil
end

local function directory_panel(path)
  local rows, err = entries(path)
  local lines = {}
  for _, entry in ipairs(rows) do
    entry.label.fg = entry.directory and "accent" or "text"
    lines[#lines + 1] = { spans = {
      entry.label, { text = entry.directory and "  dir" or "  file", fg = "muted" },
    } }
  end
  if #lines == 0 then lines[1] = { text = err or "No entries", fg = "muted" } end
  return { lines = lines }
end

local function file_panel(path)
  local details = api.run { "stat", "-c", "%F\n%s\n%A\n%U:%G\n%y", "--", path }
  local values = {}
  for line in details.stdout:gmatch("[^\r\n]+") do
    values[#values + 1] = line
  end
  local labels = { "Type", "Size", "Mode", "Owner", "Modified" }
  local lines = {}
  for index, label in ipairs(labels) do
    local value = values[index] or ""
    if label == "Size" and value ~= "" then value = value .. " bytes" end
    lines[#lines + 1] = {
      spans = {
        { text = string.format("%-10s", label), bold = true, fg = "muted" },
        { text = value, fg = "text" },
      },
    }
  end
  if #values == 0 then
    lines[1] = { spans = { { text = "Unable to read file metadata", fg = "danger" } } }
  end
  return { lines = lines }
end

local function select_current(event)
  if event.row then api.exit({ event.row.result }) end
end

local function show(dir, focus_path)
  local rows, err = entries(dir)
  local cursor
  if focus_path then
    for index, row in ipairs(rows) do
      if row.result == focus_path then cursor = index; break end
    end
  end
  if #rows == 0 then rows[1] = { label = err or "No entries" } end
  local function parent()
    if dir ~= "/" then
      show(dir:match("^(.+)/[^/]+$") or "/", dir)
    end
  end
  local function descend(event)
    if event.row and event.row.directory then show(event.row.result) end
  end
  api.show {
    status = dir, layout = "right", rows = rows, cursor = cursor,
    bindings = {
      { keys = { "Enter" }, op = os.getenv("LUAPICK_CD") == "1" and select_current or "run", label = "select" },
      { keys = { "Tab" }, op = "mark", label = "mark" },
      { keys = { "h", "Left" }, op = parent, label = "parent directory" },
      { keys = { "l", "Right" }, op = descend, label = "enter directory" },
      { keys = { "J" }, op = api.scroll(1), label = "scroll preview down" },
      { keys = { "K" }, op = api.scroll(-1), label = "scroll preview up" },
      { keys = { "H" }, op = api.hscroll(-2), label = "scroll preview left" },
      { keys = { "L" }, op = api.hscroll(2), label = "scroll preview right" },
      { keys = { "." }, label = "toggle hidden files", op = function()
        hidden = not hidden
        show(dir)
      end },
    },
    focus = function(row)
      if row.directory then return directory_panel(row.result) end
      return file_panel(row.result)
    end,
  }
end
local cwd = api.run { "pwd" }
assert(cwd.ok, cwd.stderr)
show((cwd.stdout:gsub("\n$", "")))
