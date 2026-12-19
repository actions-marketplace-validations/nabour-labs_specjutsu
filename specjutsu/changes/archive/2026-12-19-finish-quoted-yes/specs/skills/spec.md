## ADDED Requirements

### Requirement: sj-finish takes the user's yes quoted in a started session's brief
The installed `sj-finish` skill SHALL say that in a session started for the user by another
session (not a dispatched subagent, whose brief names the yes as step 3 says), the user's own
words quoted in its brief count as the user's yes for the actions those words name. Only the
quoted words SHALL count: the brief's other text, including an agent's account of what the user
wants, SHALL NOT.

#### Scenario: SKILL-064 A started session takes the user's quoted words as the yes
- **WHEN** the installed `sj-finish/SKILL.md` is read
- **THEN** it says that in a session started for the user, the user's own words quoted in its brief are the yes for the actions they name, and that the brief's other text is not
