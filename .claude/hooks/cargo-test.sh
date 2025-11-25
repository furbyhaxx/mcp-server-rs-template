#!/usr/bin/env bash


input="$(cat)"


CMD_OUTPUT="$(cargo test --workspace --color=never $@ 2>&1)"
CMD_EXIT=$?

if [[ ! "$CMD_EXIT" == "0" ]] && [[ ! "$CMD_EXIT" == "100" ]]; then
  echo "<system-reminder>" >&2
  echo "Command failed: cargo test $@ with exit code $CMD_EXIT" >&2
  echo "<critical>These must be fixed NOW, if related to your current work or not!</critical>" >&2
  echo "<command-output filtered=\"true\">" >&2
  _failed="$(echo -e "$CMD_OUTPUT" | grep '\.\.\. FAILED')"
  _lf="$(echo "$CMD_OUTPUT" | grep -n 'failures:' | head -n1 | cut -d':' -f1)"
  if [[ -n "$_lf" ]]; then
    _failure_block="$(echo "$CMD_OUTPUT" | tail -n+$_lf)"
  else
    _failure_block=""
  fi
  #CMD_OUTPUT_FILTERED=$(echo "$CMD_OUTPUT" | grep "... FAILED")


  echo "# Failed" >&2
  echo "$_failed" >&2
  echo "# Failures" >&2
  echo "$_failure_block" >&2
  echo "</command-output>" >&2
  echo "</system-reminder>" >&2

  if [[ -n "$DEBUG_HOOK" ]]; then
    echo ":: Hook Debug Output"
    echo "========================="
    echo "CMD_OUTPUT="
    echo "$CMD_OUTPUT"
    echo "========================="
    echo "_failed="
    echo "$_failed"
    echo "========================="
    echo "_lf="
    echo "$_lf"
    echo "========================="
    echo "_failure_block="
    echo "$_failure_block"
    echo "========================="
  fi
  


  exit 2 # show stderr to claude and block continuation
else
  exit 0 # ok
fi 