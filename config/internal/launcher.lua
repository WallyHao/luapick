-- Choose a Lua backend. The selected backend runs in this process; q in a
-- backend returns here, and q here exits the picker.

local root = os.getenv("LUAPICK_ROOT") or "."
local directory = root .. "/config/lua"
local result = api.run { "find", directory, "-type", "f", "-name", "*.lua", "-print0" }
local paths = {}
for path in result.stdout:gmatch("[^%z]+") do paths[#paths + 1] = path end
table.sort(paths)

local rows = {}
for _, path in ipairs(paths) do
  local label = path:sub(#directory + 2)
  rows[#rows + 1] = {
    label = label,
    activate = function()
      api.push()
      api.script(path)
      local ok, err = pcall(dofile, path)
      if not ok then
        api.back()
        api.feedback("Failed to load " .. label .. ": " .. tostring(err))
      end
    end,
  }
end
if #rows == 0 then
  rows[1] = { label = result.ok and "No Lua backends found" or result.stderr }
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
