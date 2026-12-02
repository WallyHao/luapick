-- Example backend: pick a Wi-Fi network, then type its credentials.
--
-- Needs nmcli. When it is missing the list says so; nothing raises.

local show_form

local function show_list()
  local rows, seen = {}, {}
  local result = api.run { "nmcli", "-t", "-f", "ACTIVE,SSID,SIGNAL,SECURITY", "device", "wifi", "list" }
  local active_ssid
  for line in result.stdout:gmatch("[^\r\n]+") do
    local active, ssid, signal, security = line:match("^(%a+):(.*):(%d+):(.*)$")
    if ssid then
      ssid = ssid:gsub("\\(.)", "%1")
      local connected = active == "yes"
      if connected then active_ssid = ssid end
      if ssid ~= "" then
        if seen[ssid] then
          if connected then seen[ssid].value = signal .. "%  connected" end
        else
          local row = {
            label = ssid,
            value = signal .. "%" .. (connected and "  connected" or ""),
            activate = function()
              show_form(ssid, security ~= "" and security ~= "--")
            end,
          }
          seen[ssid] = row
          rows[#rows+1] = row
        end
      end
    end
  end
  if #rows == 0 then rows[1] = { label = result.ok and "No Wi-Fi networks" or "Could not list networks with nmcli" } end
  -- Keep the network in use at the top and say so in its value.
  if active_ssid and seen[active_ssid] then
    local current = seen[active_ssid]
    for index, row in ipairs(rows) do
      if row == current then
        table.remove(rows, index)
        table.insert(rows, 1, current)
        break
      end
    end
  end
  local status
  if not result.ok then
    status = "Wi-Fi · unavailable"
  elseif active_ssid then
    status = "Wi-Fi · connected: " .. active_ssid
  else
    status = "Wi-Fi · not connected"
  end
  api.show {
    status = status,
    rows = rows,
    bindings = { { keys = { "Enter" }, op = "run", label = "connect to network" } },
  }
end

function show_form(ssid, secured)
  if not secured then
    api.feedback("Connecting…")
    local result = api.run { "nmcli", "device", "wifi", "connect", ssid }
    if result.ok then
      show_list()
      return api.feedback("Connected to " .. ssid)
    end
    return api.feedback("Connection failed.")
  end

  local function connect(values)
    api.feedback("Connecting…")
    local identity = values.identity ~= "" and values.identity .. "\n" or ""
    local result = api.run({ "nmcli", "--ask", "device", "wifi", "connect", ssid }, identity .. values.password .. "\n")
    if result.ok then
      show_list()
      return api.feedback("Connected to " .. ssid)
    end
    api.feedback("Connection failed. Edit the credentials and retry.")
  end
  api.show {
    status = "Wi-Fi / " .. ssid, layout = "below",
    preview = "Identity is optional. Enter the password, then select Connect.",
    bindings = {
      { keys = { "Enter" }, op = "run", label = "connect / edit field" },
      { keys = { "h", "Left" }, op = show_list, label = "back to network list" },
    },
    rows = {
      { label = "Identity", field = { key = "identity" } },
      { label = "Password", field = { key = "password", required = true, secret = true } },
      { label = "Connect", activate = api.submit(connect) },
    },
  }
end
show_list()
