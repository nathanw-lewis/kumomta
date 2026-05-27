---@meta

---@class kumomta.spf
local M = {}

---@class kumomta.CheckHostParams
---@field Example: checking the SPF policy any kumo
---@field See Also: any * msg:add_authentication_results()

---@param PARAMS kumomta.CheckHostParams
function M.check_host(PARAMS) end

---@param MESSAGE kumomta.Message
---@param OPT_RESOLVER_NAME any
function M.check_msg(MESSAGE, OPT_RESOLVER_NAME) end

return M
