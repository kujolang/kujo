// Optional single-file copy for offline review. No dependencies.
import {readFileSync, writeFileSync} from 'node:fs';
const read = name => readFileSync(new URL('public/'+name, import.meta.url));
const embed = (name,type) => 'data:'+type+';base64,'+read(name).toString('base64');
const html = read('index.html').toString()
  .replace(/<link rel="preload".*\n/, '')
  .replace(/(src|href)="(share\/[\w-]+\.(png|zip))"/g, (_,attr,path,ext) =>
    attr+'="'+embed(path,ext==='zip'?'application/zip':'image/png')+'"')
  .replaceAll('k.svg', embed('k.svg','image/svg+xml'))
  .replace('<link rel="stylesheet" href="style.css">', () => '<style>'+read('style.css')+'</style>')
  .replace('chip.svg', embed('chip.svg','image/svg+xml'))
  .replace('DepartureMono-Regular.woff2', embed('DepartureMono-Regular.woff2','font/woff2'))
  .replace(/<script src=.*\n/g,'')
  .replace('</body>', () => '<script>'+read('baseline.js')+'\n'+read('data.js')+'\n'+read('app.js')+'</script>\n</body>');
writeFileSync(process.argv[2], html+'\n<!--\n'+read('DepartureMono-LICENSE.txt')+'\n-->\n', {flag:'wx'});
