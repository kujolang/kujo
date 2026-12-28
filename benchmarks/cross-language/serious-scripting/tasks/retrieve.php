<?php
$data = json_decode(file_get_contents('input'), true, 512, JSON_THROW_ON_ERROR);
$query = $data['query'];
$scores = [];
foreach ($data['rows'] as $row) {
    $dot = $norm = 0;
    foreach ($row as $j => $x) {
        $dot += $query[$j] * $x;
        $norm += $x * $x;
    }
    $scores[] = $dot / sqrt($norm);
}
arsort($scores, SORT_NUMERIC);
$result = array_slice(array_keys($scores), 0, 10);
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
