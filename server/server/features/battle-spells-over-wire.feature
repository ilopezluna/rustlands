Feature: Hero spells over the wire (M12-T2)

  Scenario: A human casts the burst through the socket
    Given a live match with a 60-second per-turn timer
    When player 1 walks onto the seeded neutral at (5,2)
    Then a battle has started
    And the battle view shows the hero's mana as 10 of 10
    And the raiders at (14,5) are on 40 hp
    When player 1 casts static_burst at (14,5)
    Then the raiders at (14,5) are on 30 hp
    And the battle view shows the hero's mana as 5 of 10
    And the acting stack is "riflemen"

  Scenario: A second cast in the same round is refused
    Given a live match with a 60-second per-turn timer
    When player 1 walks onto the seeded neutral at (5,2)
    Then a battle has started
    When player 1 casts static_burst at (14,5)
    And player 1 tries to cast static_burst at (14,5)
    Then the action is rejected with "AlreadyCast"

  Scenario: The spell points reach the adventure map after the battle
    Given a live match with a 60-second per-turn timer
    When player 1 walks onto the seeded neutral at (5,2)
    Then a battle has started
    When player 1 casts static_burst at (14,5)
    And player 1 quick-resolves the battle
    Then player 1's hero carries 5 mana

  Scenario: Overcharge shows on the view and clears when the stack acts
    Given a live match with a 60-second per-turn timer
    When player 1 walks onto the seeded neutral at (5,2)
    Then a battle has started
    When player 1 casts overcharge at (0,5)
    Then the battle view shows 3 attack bonus on the riflemen
    And the battle view shows the hero's mana as 7 of 10
    When player 1 battle-moves to (4,5)
    Then the battle view shows 0 attack bonus on the riflemen

  Scenario: A cast with no battle running answers an error
    Given a live match with a 60-second per-turn timer
    When player 1 tries to cast static_burst at (2,2)
    Then the action is rejected with "not part of this battle"
