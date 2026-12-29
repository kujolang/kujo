<?php
$data = json_decode(file_get_contents('input'), true, 512, JSON_THROW_ON_ERROR);
$adj = [];
$last = 0;
foreach ($data as [$a, $b]) {
    $adj[$a][] = $b;
    $last = max($last, $a, $b);
}
$queue = [0];
$dist = [0];
for ($i = 0; $i < count($queue); $i++) {
    $node = $queue[$i];
    if ($node === $last) break;
    foreach ($adj[$node] ?? [] as $next) {
        if (isset($dist[$next])) continue;
        $dist[$next] = $dist[$node] + 1;
        $queue[] = $next;
    }
}
$result = $dist[$last];
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
