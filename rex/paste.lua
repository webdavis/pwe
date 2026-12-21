local options, pwe = ...
local terminal = "com.superlogical.terminal"

local function press(context, key)
  rex.block.call(terminal, "input", { block_id = context.block_id, parts = { { key = key } } })
end

local function paste(context)
  local asked, process = pcall(rex.block.call, terminal, "process", { block_id = context.block_id })
  if not asked or process.foreground.name ~= "omp" then
    rex.client.queue("pane.paste")
    return
  end
  press(context, "ctrl+shift+v")
end

rex.action({ name = "pwe_paste", title = "pwe: Paste", run = paste })
