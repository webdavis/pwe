package.path = "lua/?.lua;lua/?/init.lua;" .. package.path

local expect = dofile("lua-tests/support/expect.lua")
local count = dofile("lua-tests/support/count.lua")

local current
package.loaded["pwe.rex"] = {
  call = function(method, payload, otherwise)
    current.rex_calls[#current.rex_calls + 1] = { method = method, payload = payload }
    otherwise()
  end,
}

local function make_sut(options)
  local sut = { maps = {}, started = {}, rex_calls = {}, window = 1, neighbours = {} }
  current = sut
  vim = {
    api = {
      nvim_get_current_win = function()
        return sut.window
      end,
      nvim_create_augroup = function() end,
      nvim_create_autocmd = function() end,
    },
    cmd = {
      wincmd = function(key)
        if sut.neighbours[key] == "refused" then
          error("E11: Invalid in command-line window")
        end
        sut.window = sut.neighbours[key] or sut.window
      end,
    },
    env = {},
    system = function(command)
      sut.started[#sut.started + 1] = table.concat(command, " ")
    end,
    keymap = {
      set = function(modes, key, action)
        sut.maps[key] = { modes = table.concat(modes, " "), action = action }
      end,
    },
  }
  require("pwe").setup(options)
  sut.maps["<C-\\>"] = nil

  function sut.press(key, situation)
    sut.neighbours = situation.splits or {}
    vim.env.REX_BIN_DIR = situation.rex_folder
    vim.env.REX_SESSION = situation.session
    sut.maps[key].action()
  end

  return sut
end

local directions = { h = "left", j = "down", k = "up", l = "right" }

for key, direction in pairs(directions) do
  local pressed = "<C-" .. key .. ">"

  do
    local sut = make_sut()
    expect(pressed .. " is a normal mode key", sut.maps[pressed].modes, "n")
  end

  do
    local sut = make_sut()
    sut.press(pressed, { splits = { [key] = 2 }, rex_folder = "/rex/bin" })
    expect(pressed .. " with a split that way moves to it", sut.window, 2)
  end

  do
    local sut = make_sut()
    sut.press(pressed, { splits = { [key] = 2 }, rex_folder = "/rex/bin" })
    expect(pressed .. " with a split that way leaves Rex alone", #sut.started, 0)
  end

  do
    local sut = make_sut()
    sut.press(pressed, { rex_folder = "/rex/bin" })
    expect(pressed .. " at the last split stays in it", sut.window, 1)
  end

  do
    local sut = make_sut()
    sut.press(pressed, { rex_folder = "/rex/bin" })
    expect(pressed .. " at the last split asks Rex to move", sut.started[1], "/rex/bin/rex focus " .. direction)
  end
end

do
  local sut = make_sut()
  sut.press("<C-h>", {})
  expect("outside Rex the last split stays put", sut.window, 1)
end

do
  local sut = make_sut()
  sut.press("<C-h>", {})
  expect("outside Rex nothing is started", #sut.started, 0)
end

do
  local sut = make_sut()
  sut.press("<C-l>", { splits = { l = "refused" }, rex_folder = "/rex/bin" })
  expect("a window Neovim refuses to leave stays put", sut.window, 1)
end

do
  local sut = make_sut()
  sut.press("<C-l>", { splits = { l = "refused" }, rex_folder = "/rex/bin" })
  expect("a window Neovim refuses to leave still asks Rex to move", sut.started[1], "/rex/bin/rex focus right")
end

do
  local sut = make_sut({ keys = { left = "<M-h>" } })
  expect("a key the user chose replaces the usual one", sut.maps["<C-h>"], nil)
end

do
  local sut = make_sut({ keys = { left = "<M-h>" } })
  sut.press("<M-h>", { rex_folder = "/rex/bin" })
  expect("the chosen key moves the same way", sut.started[1], "/rex/bin/rex focus left")
end

do
  local sut = make_sut({ keys = { down = false } })
  expect("a key the user turned off is not set", sut.maps["<C-j>"], nil)
end

do
  local sut = make_sut({ keys = { left = "<M-h>", down = false } })
  expect("the other keys keep their usual place", count(sut.maps), 3)
end

do
  local sut = make_sut({ modes = { "n", "i" } })
  expect("the modes the user chose are the ones the keys work in", sut.maps["<C-h>"].modes, "n i")
end

do
  local sut = make_sut()
  sut.press("<C-k>", { rex_folder = "/rex/bin", session = "session:1" })
  expect("at the last split Rex is asked over its connection first", sut.rex_calls[1].method, "session.focus_direction")
end

do
  local sut = make_sut()
  sut.press("<C-k>", { rex_folder = "/rex/bin", session = "session:1" })
  expect("for this pane's session", sut.rex_calls[1].payload.session_id, "session:1")
end

do
  local sut = make_sut()
  sut.press("<C-k>", { rex_folder = "/rex/bin", session = "session:1" })
  expect("in the pressed direction", sut.rex_calls[1].payload.direction, "up")
end

do
  local sut = make_sut()
  sut.press("<C-k>", { rex_folder = "/rex/bin", session = "session:1" })
  expect("stopping at the outer edge", sut.rex_calls[1].payload.wrap, false)
end

do
  local sut = make_sut()
  sut.press("<C-k>", { splits = { k = 2 }, rex_folder = "/rex/bin", session = "session:1" })
  expect("with a split that way Rex is not asked at all", #sut.rex_calls, 0)
end

print("nvim navigate: ok")
