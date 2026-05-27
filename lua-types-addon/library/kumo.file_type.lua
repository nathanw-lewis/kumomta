---@meta

---@class kumomta.file_type
local M = {}

---@param BYTES any
function M.from_bytes(BYTES) end

---@param EXT any
function M.from_extension(EXT) end

---@param EXT any
function M.from_media_type(EXT) end

return M
