require 'json'
require 'base64'

result = Base64.strict_encode64(File.binread('input'))
puts JSON.generate(result)
