# Source this file in interactive zsh. Use lp with no arguments for the
# backend selector; lp and picker-cd accept [--lua FILE].
# Prefer the checkout's binary if luapick is not installed on PATH.
typeset -g _luapick_checkout=${${(%):-%x}:A:h:h:h}

picker-cd() {
  emulate -L zsh
  local picker=${commands[luapick]:-$_luapick_checkout/target/debug/luapick}
  local selected
  # Keep trailing newlines in filenames across command substitution.
  selected=$(LUAPICK_CD=1 "$picker" "$@" && print -rn -- .) || return $?
  [[ $selected == . ]] && return 0
  selected=${selected%$'\n.'}
  [[ -d $selected ]] || selected=${selected:h}
  print -rz -- "cd ${(q+)selected}"
}


# lp: select a backend; a folder chosen by files.lua is entered directly.
lp() {
  emulate -L zsh
  local picker=${commands[luapick]:-$_luapick_checkout/target/release/luapick}
  [[ -x $picker ]] || picker=$_luapick_checkout/target/debug/luapick

  if (( $# > 0 )); then
    "$picker" "$@"
    return
  fi

  local selected
  selected=$(LUAPICK_ROOT="$_luapick_checkout" LUAPICK_CD=1 "$picker" --lua "$_luapick_checkout/config/internal/launcher.lua") || return $?
  [[ -z $selected ]] && return 0
  if [[ -d $selected ]]; then
    cd -- "$selected"
  else
    print -r -- "$selected"
  fi
}
