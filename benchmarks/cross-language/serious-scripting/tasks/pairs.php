<?php
$data = json_decode(file_get_contents('input'), true, 512, JSON_THROW_ON_ERROR);
$counts = [];
$result = 0;
foreach ($data as $n) {
    $result += $counts[999 - $n] ?? 0;
    $counts[$n] = ($counts[$n] ?? 0) + 1;
}
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
