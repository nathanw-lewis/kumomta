---@meta

---@class kumomta.time
local M = {}

---@param UNIX_TIMESTAMP any
function M.from_unix_timestamp(UNIX_TIMESTAMP) end

function M.now() end

---@param DURATION any
function M.parse_duration(DURATION) end

---@param TIMESTAMP any
function M.parse_rfc2822(TIMESTAMP) end

---@param TIMESTAMP any
function M.parse_rfc3339(TIMESTAMP) end

---@param SECONDS any
function M.sleep(SECONDS) end

---@param LABEL any
---@return number
function M.start_timer(LABEL) end

---@param YEAR any
---@param MONTH any
---@param DAY any
---@param HOUR any
---@param MINUTE any
---@param SECOND any
function M.with_ymd_hms(YEAR, MONTH, DAY, HOUR, MINUTE, SECOND) end

return M
