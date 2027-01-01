Feature: The full building and unit catalog
  Green paths and exact rejects for every catalog entry (issue #43,
  re-rained on the M11-T1 build queue: constructions complete at the rollover).

  Scenario: town_hall pays and raises the daily income
    Given a 36x36 square-tile map
    And player 1 has 900 scrap and 500 cells
    When player 1 builds the town_hall
    Then player 1 has 400 scrap and 200 cells
    And player 1's town queue reads "town_hall"
    When both players end their turns
    Then player 1's town earns 200 cells a day

  Scenario: capital demands its prerequisite first
    Given a 36x36 square-tile map
    And player 1 has 4000 scrap and 800 cells and 500 components
    When player 1 tries to build the capital
    Then the build is rejected with MissingPrerequisite

  Scenario: capital pays in full and earns 800 a day
    Given a 36x36 square-tile map
    And player 1 has 5000 scrap and 2400 cells and 700 components
    When player 1 builds the town_hall
    Then player 1 has 4500 scrap and 2100 cells and 700 components
    When both players end their turns
    And player 1 builds the city_hall
    Then player 1 has 3700 scrap and 1700 cells and 500 components
    When both players end their turns
    And player 1 builds the capital
    Then player 1 has 2700 scrap and 1100 cells and 200 components
    When both players end their turns
    Then player 1's town earns 800 cells a day

  Scenario: archery_range unlocks archers
    Given a 36x36 square-tile map
    And player 1 has 3000 scrap and 900 cells and 300 components
    When player 1 builds the barracks
    When both players end their turns
    And player 1 builds the archery_range
    When both players end their turns
    And player 1 recruits 2 archers
    Then player 1 has 2000 scrap and 480 cells and 200 components
    And player 1's town garrison holds "2 archers"

  Scenario: Rebuilding a built hall is AlreadyBuilt
    Given a 36x36 square-tile map
    And player 1 has 900 scrap and 500 cells
    When player 1 builds the town_hall
    When both players end their turns
    And player 1 tries to build the town_hall
    Then the build is rejected with AlreadyBuilt

  Scenario: A nonexistent building is UnknownBuilding
    Given a 36x36 square-tile map
    When player 1 tries to build the pyramid
    Then the build is rejected with UnknownBuilding

  Scenario: A nonexistent unit is UnknownUnit
    Given a 36x36 square-tile map
    When player 1 tries to recruit 2 dragons
    Then the recruit is rejected with UnknownUnit

  Scenario: The barracks sells the starting stack too
    Given a 36x36 square-tile map
    And player 1 has 500 scrap and 300 cells
    And player 1 has built the barracks
    When player 1 recruits 2 riflemen
    Then player 1 has 100 scrap and 140 cells
    And player 1's town garrison holds "2 riflemen"

  # M24-T1: the kennel/crypt line belongs to the Swarm, so these scenarios
  # play the Swarm seat (player 2).
  Scenario: A kind needs its own dwelling
    Given a 36x36 square-tile map
    And it is player 2's turn
    And player 2's town already has the buildings "village_hall, barracks"
    And player 2 has 500 scrap and 3000 cells
    When player 2 tries to recruit 2 scavengers
    Then the recruit is rejected with NotUnlocked

  Scenario: The kennel sells scavengers
    Given a 36x36 square-tile map
    And it is player 2's turn
    And player 2's town already has the buildings "village_hall, barracks, kennel"
    And the town of player 2 has 5 scavengers available
    And player 2 has 500 scrap and 3000 cells
    When player 2 recruits 2 scavengers
    Then player 2 has 500 scrap and 2880 cells
    And player 2's town garrison holds "2 scavengers"

  Scenario Outline: The upper dwellings stock their own line
    Given a 36x36 square-tile map
    And it is player 2's turn
    And player 2's town already has the buildings "village_hall, barracks"
    And player 2 has 3000 scrap and 3000 cells and 3000 components
    When player 2 builds the <building>
    And both players end their turns
    Then the town of player 2 has <count> <kind> available

    Examples:
      | building | kind       | count |
      | kennel   | scavengers | 9     |
      | crypt    | ghouls     | 7     |

  Scenario: The wolves are the Settlers' third rung
    Given a 36x36 square-tile map
    And player 1's town already has the buildings "village_hall, barracks"
    And player 1 has 3000 scrap and 3000 cells and 3000 components
    When player 1 builds the den
    And both players end their turns
    Then the town of player 1 has 7 wolves available

  Scenario: A citadel multiplies the upper dwellings too
    Given a 36x36 square-tile map
    And it is player 2's turn
    And player 2's town already has the buildings "village_hall, barracks, fort, citadel"
    And player 2 has 3000 scrap and 3000 cells and 3000 components
    When player 2 builds the kennel
    And both players end their turns
    Then the town of player 2 has 13 scavengers available

  Scenario: The fortification chain is enforced
    Given a 36x36 square-tile map
    And player 1 has 5000 scrap and 5000 cells and 5000 components
    When player 1 tries to build the citadel
    Then the build is rejected with MissingPrerequisite
    When player 1 tries to build the castle
    Then the build is rejected with MissingPrerequisite

  Scenario: A citadel multiplies what a dwelling stocks
    Given a 36x36 square-tile map
    And player 1's town already has the buildings "village_hall, fort, citadel"
    And player 1 has 2000 scrap and 2000 cells and 2000 components
    When player 1 builds the barracks
    And both players end their turns
    Then the town of player 1 has 21 riflemen available

  Scenario: A castle doubles it
    Given a 36x36 square-tile map
    And player 1's town already has the buildings "village_hall, fort, citadel, castle"
    And player 1 has 2000 scrap and 2000 cells and 2000 components
    When player 1 builds the barracks
    And both players end their turns
    Then the town of player 1 has 28 riflemen available

  Scenario: Placing terrain off the grid is OutOfBounds
    Given a 36x36 square-tile map
    When a blocked tile is attempted at (36,5)
    Then the placement is rejected with OutOfBounds
