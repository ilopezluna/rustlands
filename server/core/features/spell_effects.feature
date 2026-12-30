Feature: Fourteen spells, eight effects (M19-T2)
  Every spell of the book resolves through the one table: damage to a stack or
  to a whole side, healing, a raise, signed attack and defense marks, and a
  dispel that clears them.

  Scenario: A level-2 storm spell costs more and hits harder
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    And the attacker hero casts with 2 power
    And the attacker has 20 mana
    And the attacker hero knows the spells "tempest"
    When the attacker casts tempest at (1,5)
    Then the raiders stand on 72 hp
    And the attacker has 12 mana left

  Scenario: A stormfront sweeps every enemy stack
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders; 10 wolves"
    And the attacker has 20 mana
    And the attacker hero knows the spells "stormfront"
    When the attacker casts stormfront
    Then the raiders stand on 88 hp
    And the wolves stand on 88 hp
    And the attacker has 8 mana left

  Scenario: Mend heals a friendly stack but never past its deployment
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    And the riflemen start the battle on 90 hp
    And the attacker has 20 mana
    And the attacker hero knows the spells "mend"
    When the attacker casts mend at (0,5)
    Then the riflemen stand on 100 hp
    And the attacker has 17 mana left

  Scenario: Bedrock restores a wounded stack
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    And the riflemen start the battle on 50 hp
    And the attacker has 20 mana
    And the attacker hero knows the spells "bedrock"
    When the attacker casts bedrock at (0,5)
    Then the riflemen stand on 90 hp
    And the attacker has 8 mana left

  Scenario: Stone skin stiffens a friendly stack's defense for its next action
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    And the attacker has 20 mana
    And the attacker hero knows the spells "stone_skin"
    When the attacker casts stone_skin at (0,5)
    Then the riflemen carry a defense bonus of 3
    When the riflemen strike at (1,5)
    Then the riflemen carry a defense bonus of 0

  Scenario: Meltdown softens an enemy stack and the strike proves it
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    And the attacker has 20 mana
    And the attacker hero knows the spells "meltdown"
    When the attacker casts meltdown at (1,5)
    Then the raiders carry a defense bonus of -3
    When the riflemen strike at (1,5)
    Then the raiders stand on 76 hp

  Scenario: Undertow weakens an enemy stack's attack
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    And the attacker has 20 mana
    And the attacker hero knows the spells "undertow"
    When the attacker casts undertow at (1,5)
    Then the raiders carry an attack bonus of -3
    When the riflemen strike at (1,5)
    Then the raiders stand on 79 hp

  Scenario: Dispel clears the enemy's mark off a friendly stack
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    And the defender has 20 mana
    And the attacker has 20 mana
    And the defender hero knows the spells "meltdown"
    And the attacker hero knows the spells "dispel"
    When the defender casts meltdown at (0,5)
    Then the riflemen carry a defense bonus of -3
    When the attacker casts dispel at (0,5)
    Then the riflemen carry a defense bonus of 0
    And the attacker has 15 mana left

  Scenario: Healing an empty hex is refused
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    And the attacker hero knows the spells "mend"
    And the attacker has 20 mana
    When the attacker casts mend at (5,5)
    Then the cast is rejected with NoStackAt
