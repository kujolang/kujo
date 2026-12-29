<?php
$result = [];
foreach (file('input', FILE_IGNORE_NEW_LINES) as $line) {
    $row = json_decode($line, true, 512, JSON_THROW_ON_ERROR);
    if ($row['cost'] >= 750) {
        $result[] = $row['id'];
    }
}
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
