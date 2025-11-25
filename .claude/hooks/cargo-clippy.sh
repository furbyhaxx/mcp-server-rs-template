#!/usr/bin/env bash


input="$(cat)"

CMD="cargo clippy --workspace --color=never $@"
CMD_OUTPUT="$($CMD 2>&1)"
CMD_EXIT=$?

if [[ -z "$MAX_OUTPUT" ]]; then
  MAX_OUTPUT=400
fi

if [[ ! "$CMD_EXIT" == "0" ]] && [[ ! "$CMD_EXIT" == "100" ]]; then
  echo "<system-reminder>" >&2
  echo "Command failed: \`${CMD}\` with exit code ${CMD_EXIT}" >&2
  echo "<critical>These must be fixed NOW, if related to your current work or not!</critical>" >&2
  _lines="$(echo "${CMD_OUTPUT}" | wc -l)"
  _must_truncate=$(($_lines > $MAX_OUTPUT))
  if [[ "$_must_truncate" == "1" ]]; then
    echo "<command-output truncated=\"true\" total_lines=\"${_lines}\">" >&2
    echo "$(echo "${CMD_OUTPUT}" | tail -n${MAX_OUTPUT})"
  else
    echo "<command-output truncated=\"false\" total_lines=\"${_lines}\">" >&2
    echo "${CMD_OUTPUT}"
  fi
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