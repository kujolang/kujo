require 'json'
data = JSON.parse(File.read('input'))

result = (2..data).count do |n|
  d = 2
  d += 1 while d * d <= n && n % d != 0
  d * d > n
end
puts JSON.generate(result)
