---@meta

---@class kumomta.dkim
local M = {}

---@class kumomta.Ed25519SignerParams
---@field domain string The domain for which the mail is being signed
---@field selector string The selector used for signing
---@field headers string[] The list of headers which should be signed
---@field atps string? Allows setting the Authorized Third-Party
---@field atpsh string? Set the Authorized Third-Party
---@field agent_user_identifier string? Sets the Agent of User Identifier
---@field expiration number? Sets the number of seconds from now to use for
---@field body_length boolean? If `true`, the body length will be included
---@field reporting boolean? If `true`, the signature will be marked as
---@field header_canonicalization any Specify the canonicalization method to be used when hashing message
---@field body_canonicalization any Specify the canonicalization method to be used when hashing message
---@field key kumomta.KeySource Specify the signing key
---@field ttl number? Specifies the time-to-live (TTL) in KumoMTA's DKIM signer
---@field over_sign any If `true` then the list of `headers` will be adjusted

---@param PARAMS kumomta.Ed25519SignerParams
function M.ed25519_signer(PARAMS) end

---@class kumomta.RsaSha256SignerParams
---@field domain string The domain for which the mail is being signed
---@field selector string The selector used for signing
---@field headers string[] The list of headers which should be signed
---@field atps string? Allows setting the Authorized Third-Party
---@field atpsh string? Set the Authorized Third-Party
---@field agent_user_identifier string? Sets the Agent of User Identifier
---@field expiration number? Sets the number of seconds from now to use for
---@field body_length boolean? If `true`, the body length will be included
---@field reporting boolean? If `true`, the signature will be marked as
---@field header_canonicalization any Specify the canonicalization method to be used when hashing message
---@field body_canonicalization any Specify the canonicalization method to be used when hashing message
---@field key kumomta.KeySource Specify the signing key data
---@field ttl number? Specifies the time-to-live (TTL) in KumoMTA's DKIM signer
---@field over_sign any If `true` then the list of `headers` will be adjusted

---@param PARAMS kumomta.RsaSha256SignerParams
function M.rsa_sha256_signer(PARAMS) end

---@param N any
function M.set_signing_threads(N) end

return M
