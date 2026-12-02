-- The host keeps a projection of the current screen. Closures stay in Lua.
local show, edit, push = api.show, api.edit, api.push
local current, generation, active_keys
local history = {}
local common = {
  { keys = { "j", "Down" }, op = { move = 1 }, label = "move down" },
  { keys = { "k", "Up" }, op = { move = -1 }, label = "move up" },
  { keys = { "/" }, op = "search", label = "search" },
  { keys = { "?" }, op = function() api.help() end, label = "show keys" },
  { keys = { "q" }, op = function() api.back() end, label = "back" },
}

function api.move(n) return { move = n } end
function api.scroll(n) return { scroll = n } end
function api.hscroll(n) return { hscroll = n } end

function api.submit(fn)
  assert(type(fn) == "function", "submit expects a function")
  return { submit = fn }
end

function api.show(view)
  local keys = {}
  for _, groups in ipairs({ common, view.bindings or {} }) do
    for _, binding in ipairs(groups) do
      assert(type(binding.keys) == "table" and #binding.keys > 0, "binding needs keys")
      assert(binding.op ~= nil, "binding needs an operation")
      for _, key in ipairs(binding.keys) do keys[key] = binding.op end
    end
  end
  for key, op in pairs(view.keys or {}) do keys[key] = op end
  local id = show(view, keys)
  current, generation, active_keys = view, id, keys
end

-- Keep the previous view so q can walk back to the launcher or the script
-- that opened the keymap.
function api.push()
  if current then
    push()
    history[#history + 1] = { view = current, keys = active_keys, layout = current.layout }
  end
end

function api.back()
  local previous = table.remove(history)
  if previous then
    generation = show(previous)
    current, active_keys = previous.view, previous.keys
  else
    api.exit()
  end
end

local function help_rows()
  local groups = type(current.help) == "table" and current.help or {}
  if current.bindings then
    groups = {}
    local listed = {}
    for _, bindings in ipairs({ current.bindings, common }) do
      for _, binding in ipairs(bindings) do
        local keys = {}
        for _, key in ipairs(binding.keys) do
          if not listed[key] and active_keys[key] == binding.op then
            keys[#keys + 1], listed[key] = key, true
          end
        end
        if #keys > 0 then groups[#groups + 1] = { keys = keys, label = binding.label } end
      end
    end
  end
  local rows = {}
  for _, group in ipairs(groups) do
    local keys = group.keys
    if type(keys) == "table" then keys = table.concat(keys, " / ") end
    if type(keys) ~= "string" then keys = "?" end
    rows[#rows + 1] = {
      label = keys,
      value = group.label or group.description or "",
      activate = function() end,
    }
  end
  return rows
end

function api.help()
  local rows = help_rows()
  if #rows == 0 then rows[1] = { label = "No keymap declared" } end
  api.push()
  api.show {
    status = "keys · " .. #rows .. " bindings",
    layout = "single",
    rows = rows,
    keys = { q = api.back, ["?"] = api.back, Esc = api.back },
  }
end

-- A row callback may delegate to the standard field editor.
function api.edit(event) edit(event.generation, event.index) end

return function(kind, id, arg)
  if id ~= generation then return end
  if kind == "tick" then
    if current.tick then current.tick() end
    return
  end
  if kind == "focus" then return current.focus(current.rows[arg], arg) end
  if kind == "search" then return current.search(arg) end
  arg.generation = id
  arg.row = current.rows[arg.index]
  local fn = arg.key and active_keys[arg.key] or arg.row.activate
  if type(fn) == "table" then return fn.submit(arg.values, arg) end
  return fn(arg)
end
