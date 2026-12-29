<?php
$data = json_decode(file_get_contents('input'), true, 512, JSON_THROW_ON_ERROR);
$result = [];
foreach ($data as $i => $doc) {
    foreach (array_unique($doc) as $word) {
        $result[$word][] = $i;
    }
}
$result = (object) $result;
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
