Feature: The blacksmith sells machines (M30-T3)
  A hero buys machines where they are forged, one of each, and carries them into
  the next battle.

  Scenario: A hero buys a ballista in town
    Given a 36x36 square-tile map
    And player 1 has 3000 scrap and 3000 cells
    And player 1 has built the blacksmith
    And hero "Ash" of player 1 at (0,0) with 1500 movement points
    When player 1 buys a ballista
    Then player 1's hero carries "ballista"
    # 3000 − 800 (the smith) − 1500 (the ballista) = 700.
    # cells: 3000 − 400 (the smith) + 100 (the day's income) = 2700.
    And player 1 has 700 scrap and 2700 cells

  Scenario: A machine needs the town
    Given a 36x36 square-tile map
    And player 1 has 3000 scrap and 3000 cells
    And player 1 has built the blacksmith
    And hero "Ash" of player 1 at (5,5) with 1500 movement points
    When player 1 tries to buy a ballista
    Then the buy is rejected with NotInTown

  Scenario: One of each is enough
    Given a 36x36 square-tile map
    And player 1 has 6000 scrap and 3000 cells
    And player 1 has built the blacksmith
    And hero "Ash" of player 1 at (0,0) with 1500 movement points
    When player 1 buys a ballista
    When player 1 tries to buy a ballista again
    Then the buy is rejected with AlreadyBuilt
