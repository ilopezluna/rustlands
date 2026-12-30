Feature: The guard posts hold the pass (M20-T3)
  A guard post is a wall, not a stack: no route crosses it until an army breaks
  it, and once breached the pass is open ground for both seats.

  # The post sits in a corridor walled off on every side but the way through,
  # so a route east MUST cross it (the map's own terrain is open ground).
  Scenario: An unbreached post blocks a route through it
    Given a 36x36 square-tile map
    And a guard post of "8 raiders" stands at (3,3)
    And a walled corridor around (3,3)
    And hero "Ash" of player 1 at (1,3) with 1000 movement points
    When "Ash" tries to move onto (5,3)
    Then the move is rejected with NoPath

  Scenario: Stepping onto the post opens its battle
    Given a 36x36 square-tile map
    And a guard post of "8 raiders" stands at (3,3)
    And hero "Ash" of player 1 at (1,3) with 1000 movement points
    When "Ash" moves onto (3,3)
    Then an encounter is pending at (3,3)
    And the encounter kind is a guard post

  Scenario: A breach opens the same corridor
    Given a 36x36 square-tile map
    And a guard post of "8 raiders" stands at (3,3)
    And a walled corridor around (3,3)
    And the guard post at (3,3) is breached
    And hero "Ash" of player 1 at (1,3) with 1000 movement points
    When "Ash" moves onto (5,3)
    Then "Ash" is at (5,3)

  Scenario: The view carries the posts this seat has seen
    Given a 36x36 square-tile map
    And a guard post of "8 raiders" stands at (1,1)
    And a guard post of "8 raiders" stands at (25,25)
    When the view for player 1 is built
    Then the view lists the guard post at (1,1) and not the one at (25,25)
