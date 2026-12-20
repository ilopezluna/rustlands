Feature: Ranged fire, wait and defend
  Scenario: Archer shoots from distance without retaliation
    Given a battle with attacker stacks "6 archers" and defender stacks "5 raiders"
    And the archers are placed at (0,5)
    And the raiders are placed at (14,5)
    When the archers shoot at (14,5)
    Then "raiders" have 4 units left
    And "raiders" have not retaliated this round

  Scenario: Adjacent archer must melee instead of shooting
    Given a battle with attacker stacks "6 archers" and defender stacks "5 raiders"
    And the archers are placed at (1,5)
    And the raiders are placed at (2,5)
    When the archers try to shoot at (2,5)
    Then the shoot is rejected with MustMelee

  Scenario: Defend expires after the stack's next real action
    Given a battle with attacker stacks "10 riflemen" and defender stacks "7 raiders"
    And the raiders are placed at (1,5)
    And the riflemen are placed at (0,5)
    When "raiders" defend
    And the riflemen strike at (1,5)
    Then "raiders" have 6 units left
    When the raiders strike at (0,5)
    And the riflemen strike at (1,5) again
    Then "raiders" have 2 units left

  Scenario: Wait defers to the end of the round
    Given a battle with attacker stacks "10 riflemen (speed 4); 6 archers (speed 3)" and defender stacks "5 raiders (speed 4)"
    When "riflemen" wait
    Then the acting order becomes "5 raiders, 6 archers, 10 riflemen"

  Scenario: Defend adds +3 defense until the next turn
    Given a battle with attacker stacks "10 riflemen" and defender stacks "5 raiders"
    And the raiders are placed at (1,5)
    And the riflemen are placed at (0,5)
    When "raiders" defend
    And the riflemen strike at (1,5)
    Then "raiders" have 4 units left
