# Independent check of compiler peak pairs and the strict memory boundary.
def median12: sort | (.[5]+.[6])/2;
def measure:
  if length!=12 or any(.[]; .[2][1]<=0 or .[3][1]<=0) then error("missing peak pair") else . end
  | (map(.[2][1])|median12) as $vm
  | (map(.[3][1])|median12) as $auto
  | (map(.[3][1]/.[2][1])|sort|.[9]) as $upper
  | {vm:$vm, automatic:$auto, excess_percent:(100*($auto-$vm)/$vm), upper:$upper,
     pass:(100*$auto < 115*$vm and $upper<1.15)};
.probes.generated.samples | measure
| if [.vm,.automatic,.upper,.pass] !=
     [$peaks[0].generated.stats.control.median,$peaks[0].generated.stats.trial.median,
      $peaks[0].generated.stats.upper,$peaks[0].generated.pass]
  then error("compiler peak mismatch") else . end
