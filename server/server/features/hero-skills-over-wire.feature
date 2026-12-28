Feature: Secondary skills ride the hero's snapshot (M17-T3)

  The skill RULE lives in the core suite: the wire has no intent that seeds XP,
  a skill or a level-up offer, so a scenario here can only pin the payload —
  which is exactly what the client reads to draw the rank pips and to price a
  rough tile in its advisory router.

  Scenario: A fresh hero carries an empty skill list
    Given a live match with a 60-second per-turn timer
    Then player 1's hero carries no skills on the wire
