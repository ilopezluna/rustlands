Feature: Adventure magic (M19-T4)
  Two spells leave the battle board for the adventure map: town portal takes
  the hero home, far sight remembers a disc of the world. Mana is the price, and
  the core charges it.

  Scenario: Town portal puts the hero back in its own town
    Given a 36x36 square-tile map
    And player 1's hero knows town_portal
    And player 1's hero has walked away from its town
    When player 1 casts town_portal
    Then player 1's hero stands on its own town tile
    And player 1's hero mana reads 0

  Scenario: Town portal needs a town
    Given a 36x36 square-tile map
    And player 1 has no town
    And player 1's hero knows town_portal
    When player 1 casts town_portal
    Then the adventure cast is rejected with NoTown

  Scenario: Mana is the price of an adventure spell
    Given a 36x36 square-tile map
    And player 1's hero knows far_sight
    When player 1's hero is spent down to 2 mana
    And player 1 casts far_sight at (20,20)
    Then the adventure cast is rejected with NotEnoughMana

  Scenario: Far sight reveals a disc that stays remembered
    Given a 36x36 square-tile map
    And player 1's hero knows far_sight
    When player 1 casts far_sight at (20,20)
    And the view for player 1 is built
    Then the view marks (22,20) seen
    And the view marks (30,30) unseen
    And player 1's hero mana reads 7

  Scenario: A spell the hero never learned cannot be cast on the map
    Given a 36x36 square-tile map
    When player 1 casts town_portal
    Then the adventure cast is rejected with UnknownSpell

  Scenario: A battle spell is not a map spell
    Given a 36x36 square-tile map
    When player 1 casts static_burst at (4,4)
    Then the adventure cast is rejected with UnknownSpell

  Scenario: Far sight outside the grid is refused
    Given a 36x36 square-tile map
    And player 1's hero knows far_sight
    When player 1 casts far_sight at (36,5)
    Then the adventure cast is rejected with OutOfBounds

  Scenario: The snapshot prices the map spells the hero knows
    Given a 36x36 square-tile map
    And player 1's hero knows town_portal
    And player 1's hero knows far_sight
    When the view for player 1 is built
    Then player 1's map spells read "town_portal 10, far_sight 3 tile"
