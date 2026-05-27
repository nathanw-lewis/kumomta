---@meta

---@class kumomta.http
local M = {}

---@class kumomta.BuildClientParams
---@field Client Methods any The returned client object has the following methods:

---@param PARAMS kumomta.BuildClientParams
function M.build_client(PARAMS) end

---@param base any
---@param PARAMS any
function M.build_url(base, PARAMS) end

---@param URL any
function M.connect_websocket(URL) end

return M
