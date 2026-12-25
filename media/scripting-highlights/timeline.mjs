export function plan() {
  const starts = [0,3.6,6,9.15,11.8,14.8,18.5,22];
  return {starts,cuts:starts.slice(1),seconds:25.5,fps:60,frames:1530,music:"action",track:"action.flac"};
}
