const video = document.querySelector('video');
const chapters = [
    [0, 'Three requests'],
    [7.2, 'Kujo 1.12'],
    [10.4, 'Selective imports'],
    [13.6, 'Batch reads and filtering'],
    [18.4, 'Ranking'],
    [21.6, 'Shortest path'],
    [24.8, 'Integer scores'],
    [28, 'HTTP/2'],
    [31.2, 'Live AI'],
    [36, 'Async completion'],
    [40, 'Promise ordering'],
    [44, 'File integrity'],
    [48.8, 'Database pools'],
    [52.8, 'Command pipelines'],
    [56, 'Sorting memory'],
    [62.4, 'JSON array counts'],
    [66.4, 'Typed built-ins'],
    [69.6, 'Tests and diagnostics'],
    [73.6, 'Source inventory'],
    [76.8, 'Bytecode'],
    [80, 'Platforms'],
    [83.2, 'Delivery'],
];
const buttons = chapters.map(([at, label]) => {
    const button = document.createElement('button');
    button.textContent =
        new Date(Math.round(at * 1000)).toISOString().slice(14, 19) +
        '  ' +
        label;
    button.onclick = () => {
        video.currentTime = at + 0.04;
        video.scrollIntoView({ block: 'center' });
        video.play();
    };
    document.querySelector('#chapters').appendChild(button);
    return button;
});
video.ontimeupdate = () => {
    const active = chapters.findLastIndex(([at]) => at <= video.currentTime);
    buttons.forEach((button, index) =>
        button.setAttribute('aria-current', String(index === active)),
    );
};
