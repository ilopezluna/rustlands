Feature: Towns anchor each player's economy
  Scenario: Every player starts with a town on their spawn tile
    Given a 36x36 square-tile map
    Then player 1's town stands at (0,0) and player 2's at (15,15)

  Scenario: Visiting the own town collects the garrison into the army
    Given a 36x36 square-tile map
    And hero "Ash" at (2,0) with 1000 movement points
    And player 1's town garrison holds 8 raiders
    When "Ash" moves onto (0,0)
    Then the army of "Ash" reads "10 riflemen; 8 raiders"

  Scenario: The enemy town tile cannot be entered, even when adjacent
    Given a 36x36 square-tile map
    And hero "Ash" at (14,15) with 1000 movement points
    When "Ash" tries to move onto (15,15)
    Then the move fails as the enemy town
