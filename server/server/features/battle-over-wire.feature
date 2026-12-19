Feature: Battles over the wire
  Scenario: Two clients fight a battle to completion
    Given a live match with a 60-second per-turn timer
    When player 1 walks onto the seeded neutral at (5,2)
    Then a battle has started
    And the battle view lists attacker stacks "10 riflemen, 4 archers"
    When player 1 quick-resolves the battle
    Then the battle ends with player 1 standing on (5,2)
    And player 1's army reads "10 riflemen; 4 archers"
