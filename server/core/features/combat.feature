Feature: Simple combat on encounter
  Scenario: Hero defeats a neutral stack
    Given a 16x16 square-tile map
    And hero "Ash" of player 1 with 10 riflemen
    And a neutral stack of 5 raiders on (1,0)
    When "Ash" moves onto (1,0)
    Then combat resolves automatically
    And "Ash" wins with at least one rifleman
    And "Ash" is at (1,0)
    And the raider stack is gone

  Scenario: Hero dies to a stronger stack
    Given a 16x16 square-tile map
    And hero "Ash" of player 1 with 2 riflemen
    And a neutral stack of 20 raiders on (1,0)
    When "Ash" moves onto (1,0)
    Then combat resolves automatically
    And player 1 loses the hero
    And player 1 is eliminated
