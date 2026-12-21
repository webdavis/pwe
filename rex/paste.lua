local options, pwe = ...

local function paste(context)
  rex.client.queue("pane.paste")
end

rex.action({ name = "pwe_paste", title = "pwe: Paste", run = paste })
