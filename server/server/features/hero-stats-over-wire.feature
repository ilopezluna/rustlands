Feature: The hero's primary stats cross the wire (M17-T1)

  Scenario: A fresh hero shows the faction seed
    Given a live match with a 60-second per-turn timer
    Then player 1's hero stands on 0 attack, 0 defense, 1 power and 1 knowledge
    And player 1's hero has a spell-point cap of 10

  Scenario: A won battle leaves the seed when no level is crossed
    Given a live match with a 60-second per-turn timer
    When player 1 walks onto the seeded neutral at (5,2)
    Then a battle has started
    When player 1 quick-resolves the battle
    Then player 1's hero stands on 0 attack, 0 defense, 1 power and 1 knowledge
    And player 1's hero carries 10 mana

  Scenario: The stats also reach the battle view's mana cap
    Given a live match with a 60-second per-turn timer
    When player 1 walks onto the seeded neutral at (5,2)
    Then a battle has started
    And the battle view shows the hero's mana as 10 of 10
