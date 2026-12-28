require 'json'
data = JSON.parse(File.read('input'))

adj = Hash.new { |h, k| h[k] = [] }
data.each { |a, b| adj[a] << b }
last = data.flatten.max
dist = {0 => 0}
queue = [0]
until queue.empty?
  node = queue.shift
  break if node == last
  adj[node].each do |dest|
    next if dist.key?(dest)
    dist[dest] = dist[node] + 1
    queue << dest
  end
end
result = dist[last]
puts JSON.generate(result)
