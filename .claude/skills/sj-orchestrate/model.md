# Model and effort

The orchestrator follows this file only when `[orchestrate]` sets `model`, `effort`,
`feature_model` or `feature_effort`. With none of the four set, nothing changes: it runs on
the session's model and effort.

## Your own session

1. Once, at start, before you start any feature, read this session's model and effort
   (`get_session` with `self`). A resume in a new session is a start too: it may be on
   another model. Don't check again on a later wake: a model the user picks during a batch
   is theirs.
2. If `model` is set and differs from the session's model, call `set_session_model` with
   `session_id` `self`. If `effort` is set and differs, call `set_session_effort` with
   `self`. The app asks the user to confirm each one. A change applies from your next
   request on.
3. If the user says no or the app refuses, as it does for a model id it doesn't offer and
   for a session a schedule or a remote coordinator started, tell the user in one line
   which model and effort the batch runs on, and carry on. Don't retry and don't ask again.

## Feature sessions

1. If `feature_model` or `feature_effort` is set, fill the brief's start line with `on go`.
   With neither set, fill the start line with `now`, set no feature session's model or
   effort, and skip the steps below.
2. Start the session with `start_session` as usual. It starts on your model and effort, and
   a change applies from its next turn, so it waits for go.
3. When the session's `STATUS <feature> started` arrives, call `set_session_model` if
   `feature_model` is set and `set_session_effort` if `feature_effort` is set, each with
   that session's id, not `self`. The app asks the user to confirm one higher than yours.
   Then send it go, saying it is the go to start the chain, so it isn't taken for the go
   after `clarified`. Not before: go that lands in its first turn would start the chain on
   the old model. The same holds for a session the user started from a card. If the user
   says no or the app refuses a switch, tell the user in one line and still send go.
4. On a resume, for a feature the batch record still shows at `started`, set its model and
   effort the same way and send it the go to start the chain.
<!-- specjutsu:generated 0622cd31bfe57091 -->
