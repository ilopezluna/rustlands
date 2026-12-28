Feature: Hero spells on the battle board (M12-T1)
  The hero casts static_burst once per round, out of a daily mana pool, without
  spending a stack's turn — a spell phase inside the tactical round.

  Scenario: A level-1 burst takes 10 hit points off the target
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    And the attacker hero casts with 1 power
    And the attacker has 10 mana
    When the attacker casts static_burst at (1,5)
    Then the raiders stand on 90 hp
    And the attacker has 5 mana left

  Scenario: Spell power scales with the hero's power
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    And the attacker hero casts with 3 power
    And the attacker has 10 mana
    When the attacker casts static_burst at (1,5)
    Then the raiders stand on 80 hp

  Scenario: A cast never spends the acting stack's turn
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    And the attacker has 10 mana
    When the attacker casts static_burst at (1,5)
    Then the acting stack is still the riflemen
    When the riflemen strike at (1,5)
    Then the raiders stand on 69 hp

  Scenario: One cast per round per side
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    And the attacker has 10 mana
    When the attacker casts static_burst at (1,5)
    And the attacker casts static_burst at (1,5)
    Then the cast is rejected with AlreadyCast

  Scenario: Mana is the price of a spell
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    And the attacker has 4 mana
    When the attacker casts static_burst at (1,5)
    Then the cast is rejected with NotEnoughMana

  Scenario: The target must be an enemy stack on the board
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    And the attacker has 10 mana
    When the attacker casts static_burst at (0,5)
    Then the cast is rejected with NotEnemy
    When the attacker casts static_burst at (5,5)
    Then the cast is rejected with NoStackAt
    When the attacker casts firestorm at (1,5)
    Then the cast is rejected with UnknownSpell

  Scenario: A burst that wipes the last defenders wins the battle
    Given a battle with attacker stacks "10 riflemen" and defender stacks "1 raiders"
    And the raiders are placed at (1,5)
    And the attacker has 10 mana
    When the attacker casts static_burst at (1,5)
    Then the attacker side wins the battle

  Scenario: Overcharge raises a friendly stack's attack for one action
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    And the attacker has 10 mana
    When the attacker casts overcharge at (0,5)
    Then the attacker has 7 mana left
    And the riflemen carry an attack bonus of 3
    When the riflemen strike at (1,5)
    Then the raiders stand on 76 hp
    And the riflemen carry an attack bonus of 0

  Scenario: Overcharge refuses an enemy stack
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    And the attacker has 10 mana
    When the attacker casts overcharge at (1,5)
    Then the cast is rejected with NotFriendly

  Scenario: The server-controlled hero's burst can end the battle
    Given a battle with attacker stacks "1 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    And the defender has 10 mana
    When the defender side plays its turns
    Then the defender side wins the battle

  Scenario: Mana refills with the new day and grows with knowledge
    Given a 36x36 square-tile map
    Then player 1's hero mana reads 10
    When player 1's hero is spent down to 2 mana
    And both players end their turns
    Then player 1's hero mana reads 10
    When player 1's hero reaches 3 knowledge
    Then player 1's hero mana max reads 30
