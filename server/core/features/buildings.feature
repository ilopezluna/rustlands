Feature: Town buildings pay for themselves
  Scenario: Daily income lands at the new day
    Given a 36x36 square-tile map
    Then player 1's town earns 100 cells a day
    When both players end their turns
    Then player 1 has 500 cells

  Scenario: Building the barracks pays its price
    Given a 36x36 square-tile map
    And player 1 has 500 scrap and 300 cells
    When player 1 builds the barracks
    Then player 1 has 100 scrap and 100 cells
    When both players end their turns
    Then player 1 has 100 scrap and 200 cells
    And player 1's town lists "village_hall, barracks"
    And player 1's town queue reads ""

  Scenario: Prerequisites and unlocks are enforced
    Given a 36x36 square-tile map
    And player 1 has 500 scrap and 300 cells
    When player 1 tries to recruit 3 raiders
    And player 1 tries to build the capital
    Then the recruit is rejected
    Then the build is rejected

  Scenario Outline: Each hall tier doubles the daily income
    Given a 36x36 square-tile map
    And player 1's town already has the buildings "<built>"
    Then player 1's town earns <income> cells a day

    Examples:
      | built                                       | income |
      | village_hall                                | 100    |
      | village_hall, town_hall                     | 200    |
      | village_hall, town_hall, city_hall          | 400    |
      | village_hall, town_hall, city_hall, capital | 800    |

  Scenario: The city hall needs the town hall
    Given a 36x36 square-tile map
    And player 1 has 3000 scrap and 3000 cells and 3000 components
    When player 1 tries to build the city_hall
    Then the build is rejected with MissingPrerequisite

  Scenario: The capital waits for the city hall
    Given a 36x36 square-tile map
    And player 1's town already has the buildings "village_hall, town_hall"
    And player 1 has 3000 scrap and 3000 cells and 3000 components
    When player 1 tries to build the capital
    Then the build is rejected with MissingPrerequisite

  Scenario: The capital builds on top of the city hall
    Given a 36x36 square-tile map
    And player 1's town already has the buildings "village_hall, town_hall, city_hall"
    And player 1 has 1000 scrap and 800 cells and 300 components
    When player 1 builds the capital
    Then player 1 has 0 scrap and 0 cells and 0 components
    And player 1's town queue reads "capital"
