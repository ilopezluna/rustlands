Feature: Battle rounds and quick resolve
  Scenario: Round 2 resets retaliations and rebuilds the queue
    Given a battle with attacker stacks "10 riflemen" and defender stacks "20 raiders"
    And the raiders are placed at (1,5)
    And the riflemen are placed at (0,5)
    When the riflemen strike the raiders four times without killing them
    And every stack has acted and the round rolls over
    Then it is round 2
    And "raiders" have not retaliated this round

  Scenario: Quick resolve fights greedily until one side dies
    Given a battle with attacker stacks "10 riflemen" and defender stacks "4 raiders"
    And the raiders are placed at (2,5)
    And the riflemen are placed at (0,5)
    When the battle is quick-resolved
    Then the attacker side wins the battle
    And the raiders are gone from the board

  Scenario: Quick resolve can end with the defender winning
    Given a battle with attacker stacks "2 riflemen" and defender stacks "20 raiders"
    And the raiders are placed at (1,5)
    And the riflemen are placed at (0,5)
    When the battle is quick-resolved
    Then the defender side wins the battle
    And the riflemen are gone from the board
