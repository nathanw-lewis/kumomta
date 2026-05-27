---@meta

---@class redis
local M = {}

---@class kumomta.OpenParams
---@field `conn:query(CMD, [ARGS])` any Issue a redis command and return the result

---@param PARAMS kumomta.OpenParams
function M.open(PARAMS) end

return M
