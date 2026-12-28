require 'json'
data = JSON.parse(File.read('input'))

result = Hash.new { |h, k| h[k] = [] }
data.each_with_index do |doc, i|
  doc.uniq.each { |word| result[word] << i }
end
puts JSON.generate(result)
