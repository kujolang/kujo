<?php
$data = json_decode(file_get_contents('input'), true, 512, JSON_THROW_ON_ERROR);
$result = 0;
for ($n = 2; $n <= $data; $n++) {
    $d = 2;
    while ($d * $d <= $n && $n % $d !== 0) {
        $d++;
    }
    if ($d * $d > $n) {
        $result++;
    }
}
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
