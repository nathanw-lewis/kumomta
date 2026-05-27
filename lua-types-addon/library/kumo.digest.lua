---@meta

---@class kumomta.digest
local M = {}

---@param ARGS any
function M.crc32(ARGS) end

---@param KEY any
---@param MSG kumomta.Message
function M.hmac_sha1(KEY, MSG) end

---@param KEY any
---@param MSG kumomta.Message
function M.hmac_sha224(KEY, MSG) end

---@param KEY any
---@param MSG kumomta.Message
function M.hmac_sha256(KEY, MSG) end

---@param KEY any
---@param MSG kumomta.Message
function M.hmac_sha384(KEY, MSG) end

---@param KEY any
---@param MSG kumomta.Message
function M.hmac_sha512(KEY, MSG) end

---@param ARGS any
function M.sha1(ARGS) end

---@param ARGS any
function M.sha224(ARGS) end

---@param ARGS any
function M.sha256(ARGS) end

---@param ARGS any
function M.sha384(ARGS) end

---@param ARGS any
function M.sha3_256(ARGS) end

---@param ARGS any
function M.sha3_384(ARGS) end

---@param ARGS any
function M.sha3_512(ARGS) end

---@param ARGS any
function M.sha512(ARGS) end

---@param ARGS any
function M.sha512_256(ARGS) end

return M
