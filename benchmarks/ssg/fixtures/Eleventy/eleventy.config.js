export default function(config) {
  config.addTransform('shell', html => '<!doctype html><html><body><main>' + html + '</main></body></html>')
  return {dir:{input:'content',output:'dist'},templateFormats:['md'],markdownTemplateEngine:false}
}
