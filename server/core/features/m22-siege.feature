Feature: The walls answer (M22-T2)
  A town's fortifications stand ON the battle map: three segments that wall the
  attacker off, and one tower per level that answers every round.

  Scenario: A fort puts a wall on the battle map
    Given a battle with attacker stacks "20 riflemen" and defender stacks "10 raiders"
    When the defender holds a fort
    Then the battle map has 3 wall segments of 60 hit points
    And the defender has 1 tower

  Scenario: A citadel raises the wall
    Given a battle with attacker stacks "20 riflemen" and defender stacks "10 raiders"
    When the defender holds a citadel
    Then the battle map has 3 wall segments of 120 hit points
    And the defender has 2 towers

  Scenario: Field battles have no wall
    Given a battle with attacker stacks "20 riflemen" and defender stacks "10 raiders"
    Then the battle map has no wall

  Scenario: A shot breaks a segment and the way opens
    Given a battle with attacker stacks "40 archers" and defender stacks "10 raiders"
    When the defender holds a fort
    And the archers shoot the wall at (11,5) down
    Then the wall segment at (11,5) is down

  Scenario: The towers fire at the strongest stack
    Given a battle with attacker stacks "20 riflemen" and defender stacks "10 raiders"
    When the defender holds a citadel
    Then the towers fire and the riflemen take damage

  Scenario: The wall stops a melee walk
    Given a battle with attacker stacks "20 riflemen" and defender stacks "10 raiders"
    When the defender holds a fort
    And the riflemen walk to the wall at (11,5)
    Then the walk is rejected with NoPath
