---@meta

---@class kumomta.fs
local M = {}

---@param pattern any
---@param relative_to any?
---@param ttl_seconds any?
---@return any[]
function M.glob(pattern, relative_to, ttl_seconds) end

---@param PATH any
---@return number
function M.metadata_for_path(PATH) end

---@param FILENAME any
---@param OPT_MODE any
function M.open(FILENAME, OPT_MODE) end

---@param path any
---@return any[]
function M.read_dir(path) end

---@param PATH any
function M.symlink_metadata_for_path(PATH) end

---@param pattern any
---@param relative_to any?
---@return any[]
function M.uncached_glob(pattern, relative_to) end

return M
