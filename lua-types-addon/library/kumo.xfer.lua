---@meta

---@class kumomta.xfer
local M = {}

---@param msg kumomta.Message
---@param opt_reason any
function M.cancel_xfer(msg, opt_reason) end

---@param msg kumomta.Message
---@return kumomta.Message
function M.get_xfer_target(msg) end

---@param msg kumomta.Message
---@param target_url any
---@param opt_reason any
function M.xfer(msg, target_url, opt_reason) end

return M
