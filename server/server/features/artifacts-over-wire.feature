Feature: Artefacts ride the map and the hero (M18-T1)

  The wire has no intent that seeds an artefact, so these scenarios pin the
  PAYLOAD: the map list a seat has seen and the hero's own bag. The rules (the
  pick-up, the bag's size, the fog) live in the core suite.

  Scenario: A fresh match carries the seeded artefact in the home sight
    Given a live match with a 60-second per-turn timer
    Then the snapshot carries an artefact on (0,3)

  Scenario: A hero with an empty bag carries none
    Given a live match with a 60-second per-turn timer
    Then player 1's hero carries no artefacts on the wire
