<?php
$data = json_decode(file_get_contents('input'), true, 512, JSON_THROW_ON_ERROR);
$query = $data['query'];
$result = [];
foreach ($data['rows'] as $row) {
    $dot = 0;
    foreach ($row as $j => $x) {
        $dot += $query[$j] * $x;
    }
    $result[] = $dot;
}
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
