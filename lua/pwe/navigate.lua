local rex = require("pwe.rex")

local usual = {
  left = { key = "<C-h>", window = "h" },
  down = { key = "<C-j>", window = "j" },
  up = { key = "<C-k>", window = "k" },
  right = { key = "<C-l>", window = "l" },
}

local function move(direction)
  local window = vim.api.nvim_get_current_win()
  pcall(vim.cmd.wincmd, usual[direction].window)
  if vim.api.nvim_get_current_win() == window then
    rex.focus(direction)
  end
end

local function setup(chosen, modes)
  for direction, usual_move in pairs(usual) do
    local key = chosen[direction]
    if key == nil then
      key = usual_move.key
    end
    if key then
      vim.keymap.set(modes, key, function()
        move(direction)
      end, { desc = "Move " .. direction .. " to the next split or pane" })
    end
  end
end

return { setup = setup }
