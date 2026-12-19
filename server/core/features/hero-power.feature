Feature: Hero stats empower their stacks
  A hero's level grants +1 attack and +1 defense to every one of its stacks
  (level 1 = a plain unit; level 3 = +2/+2). The frozen strike numbers below
  come from the engine probe, not hand arithmetic.

  Scenario: A level-3 hero's stack strikes harder
    Given a battle with attacker stacks "20 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    And the attacker hero level is 3
    When the riflemen strike at (1,5)
    Then the raiders stand on 54 hp

  Scenario: A plain hero leaves the coeff at the unit's own stats
    Given a battle with attacker stacks "20 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    When the riflemen strike at (1,5)
    Then the raiders stand on 58 hp
