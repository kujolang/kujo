<?php
$data = json_decode(file_get_contents('input'), true, 512, JSON_THROW_ON_ERROR);
$last = [];
foreach ($data as $event) {
    $last[$event['run']] = $event['status'];
}
$result = [];
foreach ($last as $run => $status) {
    if ($status === 429 || $status === 503) $result[] = $run;
}
sort($result, SORT_STRING);
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
