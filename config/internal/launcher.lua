-- Choose a Lua backend. User backends override a bundled backend with the
-- same filename; q in a backend returns here, and q here exits the picker.

local function config_dir()
  local xdg = os.getenv("XDG_CONFIG_HOME")
  if xdg and xdg ~= "" and xdg:sub(1, 1) == "/" then
    return xdg .. "/luapick"
  end
  return (os.getenv("HOME") or ".") .. "/.config/luapick"
end

local root = os.getenv("LUAPICK_ROOT") or "."
local by_name = {}
for _, directory in ipairs({ root .. "/config/lua", config_dir() .. "/lua" }) do
  local result = api.run {
    "find", directory, "-maxdepth", "1", "-type", "f", "-name", "*.lua", "-print0",
  }
  for path in result.stdout:gmatch("[^%z]+") do
    local name = path:match("[^/]+$")
    if name then by_name[name] = path end
  end
end

local names = {}
for name in pairs(by_name) do names[#names + 1] = name end
table.sort(names)

local rows = {}
for _, name in ipairs(names) do
  local path = by_name[name]
  rows[#rows + 1] = {
    label = name,
    activate = function()
      api.push()
      api.script(path)
      local ok, err = pcall(dofile, path)
      if not ok then
        api.back()
        api.feedback("Failed to load " .. name .. ": " .. tostring(err))
      end
    end,
  }
end
if #rows == 0 then
  rows[1] = { label = "No Lua backends found" }
end

api.show {
  script = "launcher.lua",
  status = "lp · choose backend",
  layout = "single",
  rows = rows,
  bindings = {
    { keys = { "Enter", "Right" }, op = "run", label = "open backend" },
    { keys = { "q" }, op = "quit", label = "quit" },
  },
}
