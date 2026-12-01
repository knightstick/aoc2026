return {
	{ "zbirenbaum/copilot.lua", enabled = false },
	{ "fang2hou/blink-copilot", enabled = false },
	{
		"saghen/blink.cmp",
		opts = function(_, opts)
			-- remove the copilot source the LazyVim extra registered
			opts.sources.default = vim.tbl_filter(function(s)
				return s ~= "copilot"
			end, opts.sources.default)
			opts.sources.providers.copilot = nil
		end,
	},
}
