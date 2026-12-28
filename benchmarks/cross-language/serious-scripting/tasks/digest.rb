require 'json'
require 'digest'

result = Digest::SHA256.file('input').hexdigest
puts JSON.generate(result)
