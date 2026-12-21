local options, pwe = ...
local detail = '"$0" statusbar --detail --width "$(tput cols)"; read -rsn1'
local open

local function is_shown(context, layer_id)
  local view, failure = rex.session.view({ session_id = context.session_id })
  if view == nil then
    error(failure, 0)
  end
  for _, window in ipairs(view.windows or {}) do
    for _, layer in ipairs(window.layers or {}) do
      if layer.layer_id == layer_id then
        return true
      end
    end
  end
  return false
end

local function peek(context)
  local layer = open
  open = nil
  if layer and is_shown(context, layer) then
    local closed, failure = rex.session.close_layer({ session_id = context.session_id, layer_id = layer })
    if closed == nil then
      error(failure, 0)
    end
    return
  end
  local opened, failure = rex.session.new_layer({
    session_id = context.session_id,
    bounds = { 0.15, 0.2, 0.7, 0.6 },
    focus = true,
    layout = rex.layout.block({
      flavor = "com.superlogical.terminal.shell",
      options = { command = { "/bin/bash", "-c", detail, pwe }, shell = "none" },
    }),
  })
  if opened == nil then
    error(failure, 0)
  end
  open = opened.layer_id
end

rex.action({ name = "pwe_peek", title = "pwe: Peek", run = peek })
rex.bind("ctrl+shift+i", "pwe_peek")

if options.send_after then
  rex.bind(options.send_after .. ">i", "pwe_peek")
end
