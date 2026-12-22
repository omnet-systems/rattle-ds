# Sourced by the other scripts: builds Rattle's standard library once, without proofs, and says where it is.
root=$(realpath "${RATTLE_ROOT:?set RATTLE_ROOT to the rattle/ folder of a Rattle checkout}")
compiler=$(realpath "${RATTLE_COMPILER:-$root/build/rattle}")
libraries=core,os,access,heap,global,alloc,std
crates=(
  core=library/core/src/lib.rt
  os=library/os/src/lib.rt,core
  access=library/access/src/lib.rt,core,os
  global=library/global/src/lib.rt,core
  alloc=library/alloc/src/lib.rt,core,global
  heap=library/heap/src/lib.rt,core,access,os
  std=library/std/src/lib.rt,core,access,alloc,global,heap,os
)
rattle() { (cd "$root" && nice -n "${RATTLE_NICE:-10}" "$compiler" "$@"); }
std=${STD_BUILD:-$here/build/std}
key=$(sha256sum "$compiler" | cut -c1-16)
if [ "$(cat "$std/key" 2>/dev/null)" != "$key" ]; then
  echo "building Rattle's standard library into $std" >&2
  mkdir -p "$std"
  below=() exports=()
  for spec in "${crates[@]}"; do
    name=${spec%%=*} rest=${spec#*=} source=${rest%%,*}
    rattle interface --crate-name "$name" --library-crates "$libraries" "${below[@]}" \
      --output "$std/$name.rti" --codegen-output "$std/$name.rtc" "$source"
    rattle bodies --crate-name "$name" --library-crates "$libraries" "${below[@]}" \
      --output "$std/$name.rtb" --export-output "$std/$name.rtg" "$source"
    rattle object "$std/$name.rtb" "${exports[@]}" --crate-name "$name" \
      --library-crates "$libraries" --output "$std/$name.rts"
    below+=(--interface "$std/$name.rti" --codegen-interface "$std/$name.rtc")
    exports+=("$std/$name.rtg")
  done
  echo "$key" > "$std/key"
fi
built=()
for spec in "${crates[@]}"; do
  name=${spec%%=*} rest=${spec#*=} deps=${rest#*,}
  [ "$deps" = "$rest" ] && deps=""
  built+=("$name=$std/$name.rti${deps:+,$deps}")
done
