export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (url.pathname !== "/Kujo-AI-Native.mp4") return new Response(null,{status:404});
    if (!["GET","HEAD"].includes(request.method)) return new Response(null,{status:405});
    const asset = path => env.ASSETS.fetch(new URL("/"+path,url).href);
    const length = Number(await (await asset("length.txt")).text());
    const size = 4 * 1024 * 1024;
    const range = request.headers.get("Range");
    let start=0, end=length-1;
    const headers = {"Content-Type":"video/mp4","Accept-Ranges":"bytes","Cache-Control":"public, max-age=3600"};
    if (range) {
      const m = /^bytes=(\d*)-(\d*)$/.exec(range);
      if (m && m[1]) {
        start=Number(m[1]);
        if(m[2]) end=Math.min(end,Number(m[2]));
      } else start=m ? Math.max(0,length-Number(m[2])) : length;
      if(start>end) return new Response(null,{status:416,headers:{"Content-Range":"bytes */"+length}});
      headers["Content-Range"]="bytes "+start+"-"+end+"/"+length;
    }
    const count=end-start+1;
    const init={status:range?206:200,headers:{...headers,"Content-Length":String(count)}};
    if(request.method==="HEAD") return new Response(null,init);
    const {readable,writable}=new FixedLengthStream(count);
    const writer=writable.getWriter();
    (async()=>{
      try {
        for(let pos=start;pos<=end;) {
          const response=await asset("part-"+Math.floor(pos/size)+".bin");
          if(!response.ok) throw Error("Missing movie segment");
          const chunk=new Uint8Array(await response.arrayBuffer());
          const offset=pos%size;
          const slice=chunk.subarray(offset,offset+end-pos+1);
          if(!slice.length) throw Error("Short movie segment");
          await writer.write(slice);
          pos+=slice.length;
        }
        await writer.close();
      } catch(error) { await writer.abort(error); }
    })();
    return new Response(readable,init);
  }
};
