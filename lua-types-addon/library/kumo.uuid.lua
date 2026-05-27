---@meta

---@class kumomta.uuid
local M = {}

function M.new_v1() end

function M.new_v4() end

function M.new_v6() end

function M.new_v7() end

---@param UUID any
function M.parse(UUID) end

return M
