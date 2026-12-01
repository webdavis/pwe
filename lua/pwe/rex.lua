local function run(arguments)
  local rex_folder = vim.env.REX_BIN_DIR
  if rex_folder == nil then
    return
  end
  table.insert(arguments, 1, rex_folder .. "/rex")
  vim.system(arguments)
end

local function focus(direction)
  run({ "focus", direction })
end

local function press_in_this_pane(key)
  local block = vim.env.REX_BLOCK
  if block == nil then
    return
  end
  run({ "api", "call", "-s", block, "client.key", vim.json.encode({ block_id = block, key = key }) })
end

return { focus = focus, press_in_this_pane = press_in_this_pane }
