import {qwikVite} from '@builder.io/qwik/optimizer'
import {qwikCity} from '@builder.io/qwik-city/vite'
import {staticAdapter} from '@builder.io/qwik-city/adapters/static/vite'
export default ({isSsrBuild})=>({
  plugins:[qwikCity({trailingSlash:true}),qwikVite(),isSsrBuild && staticAdapter({origin:'https://example.org',include:['/*']})],
  build:isSsrBuild?{ssr:true,rollupOptions:{input:['@qwik-city-plan','src/entry.ssr.tsx']}}:{}
})
