Feature: A town sells its own line (M24-T1)
  Two factions, two creature lines. A town sells its own and refuses the other's
  — checked after the dwelling gate, before the pool.

  Scenario: The two seats start as different factions
    Given a 36x36 square-tile map
    Then player 1 plays the settlers faction
    And player 2 plays the swarm faction

  Scenario: The settlers' barracks sell riflemen but not raiders
    Given a 36x36 square-tile map
    And player 1 has built the barracks
    Then player 1's town sells "riflemen"
    And player 1's town does not sell "raiders"

  Scenario: A swarm town sells the other line
    Given a 36x36 square-tile map
    And it is player 2's turn
    And player 2 has built the barracks
    Then player 2's town sells "raiders"
    And player 2's town does not sell "riflemen"

  Scenario: A foreign kind is refused
    Given a 36x36 square-tile map
    And player 1 has built the barracks
    And the town of player 1 has 5 raiders available
    And player 1 has 0 scrap and 500 cells
    When player 1 tries to recruit 1 raiders
    Then the recruit is rejected with ForeignFaction

  Scenario: The pool only ever stocks the town's line
    Given a 36x36 square-tile map
    And player 1 has built the barracks
    When the day rolls over 7 times
    Then player 1's town pool holds no raiders
    And player 1's town pool sells riflemen
