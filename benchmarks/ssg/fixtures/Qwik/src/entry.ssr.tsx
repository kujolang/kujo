import {renderToStream} from '@builder.io/qwik/server'
import {manifest} from '@qwik-client-manifest'
import Root from './root'
export default function render(opts){
  return renderToStream(<Root/>,{manifest,...opts})
}
