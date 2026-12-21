local options, pwe = ...
local terminal = "com.superlogical.terminal"
local seconds_for_pwe = 2

local function press(context, key)
  rex.block.call(terminal, "input", { block_id = context.block_id, parts = { { key = key } } })
end

local function paste(context)
  local asked, process = pcall(rex.block.call, terminal, "process", { block_id = context.block_id })
  if not asked then
    rex.client.queue("pane.paste")
    error(process, 0)
  end
  if not (process.foreground and process.foreground.name == "omp") then
    rex.client.queue("pane.paste")
    return
  end
  local answer, failure = rex.exec({ pwe, "clipboard", "get", "kind" }, { timeout = seconds_for_pwe })
  if answer and answer.stdout == "image\n" then
    press(context, "ctrl+v")
    return
  end
  press(context, "ctrl+shift+v")
  if answer == nil then
    error(failure, 0)
  end
  if answer.ok then
    return
  end
  if answer.timed_out then
    error("pwe clipboard get kind did not answer within " .. seconds_for_pwe .. " seconds", 0)
  end
  if answer.stderr == "" then
    error("pwe clipboard get kind exited with code " .. answer.code .. " and printed no reason", 0)
  end
  error(answer.stderr, 0)
end

rex.action({ name = "pwe_paste", title = "pwe: Paste", run = paste })

for _, key in ipairs(options.paste_keys or {}) do
  rex.bind(key, "pwe_paste")
end
