-- vim.opt.runtimepath:append(".nvim")  -- add <./nvim> (directory) to runtime paths
-- require("my_module")                 -- from <.nvim/lua/my_module.lua>

vim.lsp.config("rust_analyzer", {
    settings = {
        ["rust-analyzer"] = {
            -- imports = {
            --   granularity = { group = "module" },
            --   prefix = "self",
            --   cargo = { buildScripts = { enable = true } },
            --   procMacro = { enable = true },
            -- },
            check = {
                command = "clippy",
                extraArgs = { "--", "-W", "clippy::pedantic" },
            },
        },
    },
})
vim.lsp.enable("rust_analyzer")
