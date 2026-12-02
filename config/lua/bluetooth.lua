-- Browse Bluetooth devices, inspect details and operate on the selection.
local cursor = 1
local show_list

local function bluetooth(...)
  local result = api.run { "bluetoothctl", ... }
  local text = (result.stdout .. result.stderr):gsub("\27%[[%d;]*m", "")
  local error_line = text:match("Failed[^\r\n]*") or text:match("[^\r\n]*not available[^\r\n]*")
    or text:match("No default controller[^\r\n]*")
  if not result.ok or error_line then
    return nil, error_line or text:match("[^\r\n]+") or "bluetoothctl failed"
  end
  return text
end

local function finish(message, err)
  show_list()
  api.feedback(err or message)
end

local function device(mac, name)
  local details, err = bluetooth("info", mac)
  details = details or err
  local connected = details:match("Connected:%s*yes")
  local paired = details:match("Paired:%s*yes")
  local label = name ~= "" and name:gsub("%c", "?") or mac
  return {
    label = label, mac = mac, details = details,
    value = connected and "connected" or (paired and "paired" or "available"),
    activate = function(event)
      cursor = event.index
      local _, failure = bluetooth(connected and "disconnect" or "connect", mac)
      finish((connected and "Disconnected " or "Connected to ") .. label, failure)
    end,
  }
end

local function pair(event)
  if not event.row or not event.row.mac then return end
  cursor = event.index
  local mac = event.row.mac
  local _, err = bluetooth("pair", mac)
  if not err then _, err = bluetooth("trust", mac) end
  finish("Paired and trusted " .. event.row.label, err)
end

local function scan()
  api.feedback("Scanning Bluetooth…")
  local _, err = bluetooth("--timeout", "8", "scan", "on")
  finish("Scan complete", err)
end

function show_list()
  local rows = {}
  local devices, err = bluetooth("devices")
  for line in (devices or ""):gmatch("[^\r\n]+") do
    local mac, name = line:match("^Device%s+(%x%x:%x%x:%x%x:%x%x:%x%x:%x%x)%s*(.*)$")
    if mac then rows[#rows + 1] = device(mac, name) end
  end
  local count = #rows
  if count == 0 then rows[1] = { label = err or "No Bluetooth devices" } end
  api.show {
    status = err and "Bluetooth · unavailable" or ("Bluetooth · " .. count .. (count == 1 and " device" or " devices")),
    layout = "right", cursor = cursor, rows = rows,
    focus = function(row) return row.details or "" end,
    bindings = {
      { keys = { "Enter" }, op = "run", label = "connect or disconnect" },
      { keys = { "p" }, op = pair, label = "pair and trust" },
      { keys = { "r" }, op = scan, label = "scan for devices" },
      { keys = { "H" }, op = api.hscroll(-2), label = "scroll preview left" },
      { keys = { "L" }, op = api.hscroll(2), label = "scroll preview right" },
    },
  }
end

show_list()
