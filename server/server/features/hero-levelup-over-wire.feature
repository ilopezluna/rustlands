Feature: Level-up picks over the wire (M17-T2)

  Scenario: A pick with no offer waiting is refused
    Given a live match with a 60-second per-turn timer
    When player 1 picks level-up option 0
    Then the action is rejected with "NoPendingLevelUp"

  Scenario: A hero with no offer carries an empty list on the wire
    Given a live match with a 60-second per-turn timer
    Then player 1's hero has no pending level-up on the wire
