Feature: Town buildings pay for themselves
  Scenario: Daily income lands at the new day
    Given a 16x16 square-tile map
    Then player 1's town earns 100 cells a day
    When both players end their turns
    Then player 1 has 500 cells

  Scenario: Building the barracks pays its price
    Given a 16x16 square-tile map
    And player 1 has 500 scrap and 300 cells
    When player 1 builds the barracks
    Then player 1 has 100 scrap and 100 cells
    When both players end their turns
    Then player 1 has 100 scrap and 200 cells
    And player 1's town lists "village_hall, barracks"
    And player 1's town queue reads ""

  Scenario: Prerequisites and unlocks are enforced
    Given a 16x16 square-tile map
    And player 1 has 500 scrap and 300 cells
    When player 1 tries to recruit 3 raiders
    And player 1 tries to build the capital
    Then the recruit is rejected
    Then the build is rejected
