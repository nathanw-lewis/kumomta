---@meta

---@class kumomta.counter_series
local M = {}

---@param value any
function M:delta(value) end

---@param value any
function M:increment(value) end

---@param value any
function M:observe(value) end

function M:sum() end

---@param duration any
function M:sum_over(duration) end

return M
