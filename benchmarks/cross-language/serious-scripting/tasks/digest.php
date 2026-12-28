<?php
$result = hash_file('sha256', 'input');
echo json_encode($result, JSON_THROW_ON_ERROR), PHP_EOL;
