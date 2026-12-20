Feature: Battle rejects are exact
  The strike and walk guards answer their own BattleReject variant (issue #43).

  Scenario: A strike at an empty hex is NoStackAt
    Given a battle with attacker stacks "10 riflemen" and defender stacks "4 raiders"
    And the raiders are placed at (1,5)
    And the riflemen are placed at (0,5)
    When the riflemen strike at (5,5)
    Then the strike is rejected with NoStackAt

  Scenario: Striking a friendly stack is NotEnemy
    Given a battle with attacker stacks "10 riflemen; 4 archers" and defender stacks "4 raiders"
    And the raiders are placed at (1,5)
    And the archers are placed at (1,5)
    And the riflemen are placed at (0,5)
    When the riflemen strike at (1,5)
    Then the strike is rejected with NotEnemy

  Scenario: A far strike is NotAdjacent
    Given a battle with attacker stacks "10 riflemen" and defender stacks "4 raiders"
    And the raiders are placed at (14,5)
    And the riflemen are placed at (0,5)
    When the riflemen strike at (14,5)
    Then the strike is rejected with NotAdjacent
