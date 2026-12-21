local options, pwe = ...
local terminal = "com.superlogical.terminal"

local function press(context, key)
  rex.block.call(terminal, "input", { block_id = context.block_id, parts = { { key = key } } })
end

local function paste(context)
  local asked, process = pcall(rex.block.call, terminal, "process", { block_id = context.block_id })
  if not (asked and process.foreground and process.foreground.name == "omp") then
    rex.client.queue("pane.paste")
    return
  end
  local answer, failure = rex.exec({ pwe, "clipboard", "get", "kind" }, { timeout = 2 })
  if answer and answer.stdout == "image\n" then
    press(context, "ctrl+v")
    return
  end
  press(context, "ctrl+shift+v")
  if answer == nil then
    error(failure, 0)
  end
  if not answer.ok then
    error(answer.stderr, 0)
  end
end

rex.action({ name = "pwe_paste", title = "pwe: Paste", run = paste })
