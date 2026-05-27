---@meta

---@class kumomta.crypto
local M = {}

---@param ALGORITHM any
---@param CIPHERTEXT any
---@param KEY any
function M.aes_decrypt_block(ALGORITHM, CIPHERTEXT, KEY) end

---@param ALGORITHM any
---@param PLAINTEXT any
---@param KEY any
function M.aes_encrypt_block(ALGORITHM, PLAINTEXT, KEY) end

---@param PARAMS any
---@return kumomta.KeySource
function M.aws_sign_v4(PARAMS) end

return M
