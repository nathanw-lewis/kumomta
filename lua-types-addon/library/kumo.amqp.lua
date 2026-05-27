---@meta

---@class kumomta.amqp
local M = {}

---@class kumomta.BasicPublishParams
---@field routing_key string required string; the name of the queue to which to send the message
---@field payload string required string; the message to send
---@field exchange string? optional string; the exchange through which to send the message
---@field connection any the connection information, which is in turn an object with the following fields:
---@field app_id string? optional string
---@field cluster_id string? optional string
---@field content_encoding string? optional string
---@field content_type string? optional string
---@field correlation_id string? optional string
---@field delivery_mode number? optional integer
---@field expiration string? optional string
---@field headers string[]? optional field table
---@field message_id string? optional string
---@field message_type string? optional string
---@field priority number? optional integer
---@field reply_to string? optional string
---@field timestamp any? optional timestamp
---@field user_id string? optional string
---@field mandatory boolean? optional boolean
---@field immediate boolean? optional boolean

---@param PARAMS kumomta.BasicPublishParams
function M.basic_publish(PARAMS) end

---@param URI any
function M.build_client(URI) end

return M
