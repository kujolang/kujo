<?php
declare(strict_types=1);

function reject(string $reason): never {
    echo json_encode(['host_error' => $reason]), PHP_EOL;
    exit(6);
}

[, $runner, $entry, $milliseconds] = $argv;
$input = stream_get_contents(STDIN, 65537);
if (strlen($input) > 65536) reject('input');
$source = tmpfile();
fwrite($source, $input);
rewind($source);
$deadline = hrtime(true) + (int)$milliseconds * 1000000;
$child = proc_open(
    [$runner, 'run', '--untrusted', '--isolated-imports', $entry],
    [$source, ['pipe', 'w'], ['file', '/dev/null', 'w']],
    $pipes, null, ['KUJO_MODULE_PATH' => realpath('modules')]
);
if (!is_resource($child)) reject('protocol');
stream_set_blocking($pipes[1], false);
$output = '';
$failure = null;
do {
    $output .= fread($pipes[1], 8193 - strlen($output));
    $status = proc_get_status($child);
    if (strlen($output) > 8192) $failure = 'oversize';
    elseif (isset($argv[4]) && file_exists($argv[4])) $failure = 'cancelled';
    elseif (hrtime(true) >= $deadline) $failure = 'timeout';
    if ($failure !== null) {
        if ($status['running']) proc_terminate($child, 9);
        break;
    }
    if ($status['running']) usleep(5000);
} while ($status['running'] || !feof($pipes[1]));
fclose($pipes[1]);
proc_close($child);
fclose($source);
if ($failure !== null) reject($failure);
$code = $status['exitcode'];
function position(mixed $n): bool {
    return $n === null || (is_int($n) && $n > 0);
}
$reply = json_decode($output, false, 64);
if (($reply->v ?? null) !== 1) reject('protocol');
$failure = $reply->error ?? null;
$success = $code === 0 && ($reply->ok ?? null) === true &&
    is_array($reply->results ?? null) && !property_exists($reply, 'error');
$rejected = $code === 4 && ($reply->ok ?? null) === false &&
    !property_exists($reply, 'results') && is_string($failure->code ?? null) &&
    $failure->code !== '' && property_exists($failure, 'call') && property_exists($failure, 'row') &&
    position($failure->call) && position($failure->row);
if (!$success && !$rejected) reject('protocol');
echo $output;
exit($code);
