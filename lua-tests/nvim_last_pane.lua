package.path = "lua/?.lua;lua/?/init.lua;" .. package.path

local expect = dofile("lua-tests/support/expect.lua")

local back = "<C-\\>"
local in_rex = { rex_folder = "/rex/bin", block = "block:a" }
local outside_rex = {}

local function make_sut(options)
  local sut = { maps = {}, events = {}, window = 1, floating = {}, closed = {} }

  local function happen(event)
    for _, callback in ipairs(sut.events[event] or {}) do
      callback()
    end
  end

  vim = {
    env = {},
    json = {
      encode = function(value)
        return value
      end,
    },
    system = function(command)
      sut.started = command
    end,
    keymap = {
      set = function(modes, key, action)
        sut.maps[key] = { modes = table.concat(modes, " "), action = action }
      end,
    },
    cmd = {
      wincmd = function() end,
    },
    api = {
      nvim_create_augroup = function(name)
        return name
      end,
      nvim_create_autocmd = function(event, autocmd)
        sut.events[event] = sut.events[event] or {}
        table.insert(sut.events[event], autocmd.callback)
      end,
      nvim_get_current_win = function()
        return sut.window
      end,
      nvim_set_current_win = function(window)
        sut.window = window
        happen("WinEnter")
      end,
      nvim_win_get_config = function()
        return { relative = sut.floating[sut.window] and "editor" or "" }
      end,
      nvim_win_is_valid = function(window)
        return not sut.closed[window]
      end,
    },
  }
  for _, name in ipairs({ "pwe", "pwe.navigate", "pwe.last_pane", "pwe.rex" }) do
    package.loaded[name] = nil
  end
  require("pwe").setup(options)

  function sut.enter(window)
    sut.window = window
    happen("WinEnter")
  end

  function sut.enter_popup(popup)
    sut.floating[popup] = true
    sut.enter(popup)
  end

  function sut.close(window)
    sut.closed[window] = true
  end

  function sut.leave_neovim()
    happen("FocusLost")
  end

  function sut.press(key, situation)
    sut.started = nil
    vim.env.REX_BIN_DIR = situation.rex_folder
    vim.env.REX_BLOCK = situation.block
    sut.maps[key].action()
  end

  function sut.asked_rex()
    return sut.started ~= nil
  end

  function sut.sent()
    return sut.started[7]
  end

  return sut
end

do
  local sut = make_sut()
  expect("ctrl-\\ is a normal mode key", sut.maps[back].modes, "n")
end

do
  local sut = make_sut()
  sut.press(back, in_rex)
  expect(
    "it asks Rex to take a key in this pane's session",
    table.concat(sut.started, " ", 1, 6),
    "/rex/bin/rex api call -s block:a client.key"
  )
end

do
  local sut = make_sut()
  sut.press(back, in_rex)
  expect("the key goes to this pane", sut.sent().block_id, "block:a")
end

do
  local sut = make_sut()
  sut.press(back, in_rex)
  expect("the key is the one Rex keeps for Neovim", sut.sent().key.key, "f20")
end

do
  local sut = make_sut()
  sut.press(back, in_rex)
  expect("with all four modifiers", sut.sent().key.mods, "shift+ctrl+alt+super")
end

do
  local sut = make_sut()
  sut.press(back, in_rex)
  expect("as a press", sut.sent().key.action, "press")
end

do
  local sut = make_sut()
  sut.press(back, outside_rex)
  expect("outside Rex nothing is started", sut.asked_rex(), false)
end

do
  local sut = make_sut({ keys = { last = "<M-Tab>" } })
  expect("a key the user chose replaces the usual one", sut.maps[back], nil)
end

do
  local sut = make_sut({ keys = { last = "<M-Tab>" } })
  sut.press("<M-Tab>", in_rex)
  expect("the chosen key asks Rex the same way", sut.sent().key.key, "f20")
end

do
  local sut = make_sut({ keys = { last = false } })
  expect("a key the user turned off is not set", sut.maps[back], nil)
end

do
  local sut = make_sut({ modes = { "n", "i" } })
  expect("the modes the user chose are the ones the key works in", sut.maps[back].modes, "n i")
end

do
  local sut = make_sut()
  sut.enter(2)
  sut.press(back, in_rex)
  expect("after a move between splits it starts nothing", sut.asked_rex(), false)
end

do
  local sut = make_sut()
  sut.enter(2)
  sut.press(back, in_rex)
  expect("after a move between splits it goes back to the split before", sut.window, 1)
end

do
  local sut = make_sut()
  sut.enter(2)
  sut.press(back, in_rex)
  sut.press(back, in_rex)
  expect("pressed again it returns to the split it left", sut.window, 2)
end

do
  local sut = make_sut()
  sut.enter(2)
  sut.enter_popup(9)
  sut.enter(2)
  sut.press(back, in_rex)
  expect("after leaving a popup that is still open, it starts nothing", sut.asked_rex(), false)
end

do
  local sut = make_sut()
  sut.enter(2)
  sut.enter_popup(9)
  sut.enter(2)
  sut.press(back, in_rex)
  expect("it goes back into the popup", sut.window, 9)
end

do
  local sut = make_sut()
  sut.enter(2)
  sut.enter_popup(9)
  sut.enter(2)
  sut.press(back, in_rex)
  sut.press(back, in_rex)
  expect("pressed again it returns to the split", sut.window, 2)
end

do
  local sut = make_sut()
  sut.enter(2)
  sut.enter_popup(9)
  sut.close(9)
  sut.enter(2)
  sut.press(back, in_rex)
  expect("a popup that was closed is passed over for the split before it", sut.window, 1)
end

do
  local sut = make_sut({ last_includes_popups = false })
  sut.enter(2)
  sut.enter_popup(9)
  sut.enter(2)
  sut.press(back, in_rex)
  expect("told to leave popups out, it goes to the split before and never the popup", sut.window, 1)
end

do
  local sut = make_sut()
  sut.enter(2)
  sut.enter(3)
  sut.close(2)
  sut.press(back, in_rex)
  expect("with the split before closed, it starts nothing", sut.asked_rex(), false)
end

do
  local sut = make_sut()
  sut.enter(2)
  sut.enter(3)
  sut.close(2)
  sut.press(back, in_rex)
  expect("and goes to the split before that", sut.window, 1)
end

do
  local sut = make_sut()
  sut.enter(2)
  sut.leave_neovim()
  sut.press(back, in_rex)
  expect("after Neovim lost focus to another pane it asks Rex", sut.asked_rex(), true)
end

do
  local sut = make_sut()
  sut.enter(2)
  sut.leave_neovim()
  sut.press(back, in_rex)
  expect("after Neovim lost focus the split stays", sut.window, 2)
end

do
  local sut = make_sut()
  sut.enter(2)
  sut.press("<C-l>", outside_rex)
  sut.press(back, outside_rex)
  expect("a move key at the outer edge, where nothing moves, starts nothing on ctrl-\\", sut.asked_rex(), false)
end

do
  local sut = make_sut()
  sut.enter(2)
  sut.press("<C-l>", outside_rex)
  sut.press(back, outside_rex)
  expect("and ctrl-\\ still goes to the split before", sut.window, 1)
end

do
  local sut = make_sut()
  sut.enter(2)
  sut.close(1)
  sut.press(back, in_rex)
  expect("with the split before closed it asks Rex", sut.asked_rex(), true)
end

do
  local sut = make_sut()
  sut.press(back, in_rex)
  expect("with one split only it asks Rex", sut.asked_rex(), true)
end

do
  local sut = make_sut()
  sut.enter(2)
  sut.press(back, outside_rex)
  expect("outside Rex it still goes back to the split before", sut.asked_rex(), false)
end

do
  local sut = make_sut()
  sut.enter(2)
  sut.press(back, outside_rex)
  expect("outside Rex the split changes", sut.window, 1)
end

do
  local sut = make_sut({ last_goes_to = "pane" })
  sut.enter(2)
  sut.press(back, in_rex)
  expect("told to go to panes only, it asks Rex after a move between splits", sut.asked_rex(), true)
end

do
  local sut = make_sut({ last_goes_to = "pane" })
  sut.enter(2)
  sut.press(back, in_rex)
  expect("told to go to panes only, the split stays", sut.window, 2)
end

do
  local sut = make_sut({ last_goes_to = "split" })
  sut.enter(2)
  sut.leave_neovim()
  sut.press(back, in_rex)
  expect("told to stay in Neovim, it goes to the other split even after focus was lost", sut.asked_rex(), false)
end

do
  local sut = make_sut({ last_goes_to = "split" })
  sut.enter(2)
  sut.leave_neovim()
  sut.press(back, in_rex)
  expect("told to stay in Neovim, the split changes", sut.window, 1)
end

do
  local sut = make_sut({ last_goes_to = "split" })
  sut.press(back, in_rex)
  expect("told to stay in Neovim with one split only, it asks Rex", sut.asked_rex(), true)
end

print("nvim last pane: ok")
