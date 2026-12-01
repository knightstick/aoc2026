vim.api.nvim_create_autocmd("BufNewFile", {
	pattern = "*/src/bin/day*.rs",
	command = "0r template/day.rs | $d",
})
