<?php
$data = json_decode(file_get_contents('input'), true, 512, JSON_THROW_ON_ERROR);
$result = [];
$total = 0;
foreach ($data as $i => $n) {
    $total += $n;
    if ($i >= 16) {
        $total -= $data[$i - 16];
    }
    if ($i >= 15) {
        $result[] = $total;
    }
}
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
