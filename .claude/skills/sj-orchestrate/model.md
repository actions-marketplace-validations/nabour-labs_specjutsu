# Model and effort

The orchestrator follows this file only when `[orchestrate]` sets `model`, `effort`,
`feature_model` or `feature_effort`. With none of the four set, nothing changes: it runs on
the session's model and effort.

## Your own session

1. Once, at start, before you start any feature, read this session's model and effort
   (`get_session` with `self`). Don't check again on a later wake: a model the user picks
   during a batch is theirs.
2. If `model` is set and differs from the session's model, call `set_session_model` with
   `session_id` `self`. If `effort` is set and differs, call `set_session_effort` with
   `self`. The app asks the user to confirm each one. A change applies from your next
   request on.
3. The model must be an id the app's model picker offers. If the app answers that it is not,
   its answer lists the ids it offers: use the one for the same model, once. If none
   matches, treat the switch as refused.
4. If the user says no or the app refuses, as it does when a schedule or a remote
   coordinator started the session, tell the user in one line which model and effort the
   batch runs on, and carry on. Don't retry and don't ask again.
<!-- specjutsu:generated a6696bc1bf5c995f -->
