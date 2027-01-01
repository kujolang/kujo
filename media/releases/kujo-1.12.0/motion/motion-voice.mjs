import fs from 'node:fs';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
const list = JSON.parse(fs.readFileSync('motion-voice.json'));
if (!process.argv.includes('--allow-tts'))
    throw Error(
        'This uses ElevenLabs credits. Pass --allow-tts to generate missing motion-takes.',
    );
const id = 'nPczCjzI2devNBz1zQrb',
    key = execFileSync(
        'security',
        [
            'find-generic-password',
            '-s',
            'kujo-videoops-elevenlabs',
            '-a',
            'videoops',
            '-w',
        ],
        { encoding: 'utf8' },
    ).trim();
const headers = { 'xi-api-key': key, 'content-type': 'application/json' };
let sub = await (
    await fetch('https://api.elevenlabs.io/v1/user/subscription', { headers })
).json();
if (
    !sub.tier ||
    sub.tier == 'free' ||
    sub.character_limit - sub.character_count < 1800
)
    throw Error('Check plan');
fs.mkdirSync('motion-takes', { recursive: true });
for (let [name, line] of list.slice(
    0,
    process.argv.includes('--audition') ? 1 : list.length,
)) {
    let text = line
        .replaceAll('Kujo 1.12', 'Koo-joh one point twelve')
        .replaceAll('Kujo', 'Koo-joh')
        .replace('one eleven', 'one point eleven')
        .replaceAll('JSON', 'Jason')
        .replace('SQLite', 'Sequel light')
        .replace('MySQL', 'My sequel');
    const body = JSON.stringify({
        text,
        model_id: 'eleven_v4',
        voice_settings: { stability: 0.5 },
    });
    let file = 'motion-takes/' + name,
        hash = createHash('sha256')
            .update(id + body)
            .digest('hex');
    if (
        fs.existsSync(file + '.json') &&
        JSON.parse(fs.readFileSync(file + '.json')).hash === hash
    )
        continue;
    const r = await fetch(
        'https://api.elevenlabs.io/v1/text-to-speech/' +
            id +
            '/with-timestamps?output_format=mp3_44100_128',
        { headers, body, method: 'POST' },
    );
    if (!r.ok)
        throw Error(
            name + ' ' + r.status + ' ' + (await r.text()).slice(0, 240),
        );
    let data = await r.json();
    let a = data.alignment;
    fs.writeFileSync(file + '.mp3', Buffer.from(data.audio_base64, 'base64'));
    fs.writeFileSync(
        file + '.json',
        JSON.stringify({
            text,
            hash,
            id,
            model: 'eleven_v4',
            tier: sub.tier,
            at: new Date().toISOString(),
            alignment: a,
        }),
    );
    console.log(name, a.character_end_times_seconds.at(-1));
}
