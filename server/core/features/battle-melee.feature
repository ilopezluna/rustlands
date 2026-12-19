Feature: Melee strikes and retaliation
  Scenario: Melee hit with a single retaliation
    Given a battle with attacker stacks "10 riflemen" and defender stacks "5 raiders"
    And the raiders are placed at (1,5)
    And the riflemen are placed at (0,5)
    When the riflemen strike at (1,5)
    Then "raiders" have 3 units left
    And "raiders" have already retaliated this round
    And "riflemen" have 10 units left
    And "riflemen" have some hit points lost

  Scenario: No second retaliation within the same round (engine-level)
    Given a battle with attacker stacks "10 riflemen" and defender stacks "5 raiders"
    And the raiders are placed at (1,5)
    And the riflemen are placed at (0,5)
    When the riflemen strike at (1,5)
    And the riflemen strike at (1,5) again
    Then "raiders" have 1 unit left
    And "raiders" have not retaliated again
    And "riflemen" have 10 units left
    And "riflemen" have some hit points lost
