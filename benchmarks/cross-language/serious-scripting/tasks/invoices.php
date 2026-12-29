<?php
$file = fopen('input', 'r');
$result = 0;
while (($row = fgetcsv($file, escape: '')) !== false) {
    $result += (int) $row[2];
}
fclose($file);
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
