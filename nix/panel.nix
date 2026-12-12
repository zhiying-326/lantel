{ runCommand }:

runCommand "lantel-panel" { } ''
  mkdir -p $out/share/lantel/panel
  cp -r ${../crates/lantel-panel/web}/. $out/share/lantel/panel/
''
