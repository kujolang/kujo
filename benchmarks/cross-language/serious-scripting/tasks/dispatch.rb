require 'json'
data = JSON.parse(File.read('input'))

allowed = %w[read search]
result = data.select { |c| allowed.include?(c['tool']) && c['units'] <= 500 }
             .map { |c| c['id'] }
puts JSON.generate(result)
