Feature: One construction per day
  A build queues and completes at the day rollover; the cost is committed at
  queue time (HoMM3 cadence: one construction per day, no refunds, M11-T1).

  Scenario: Queuing pays now and completes at the rollover
    Given a 16x16 square-tile map
    And player 1 has 500 scrap and 300 cells
    When player 1 builds the barracks
    Then player 1 has 100 scrap and 100 cells
    And player 1's town queue reads "barracks"
    And player 1's town lists "village_hall"
    When both players end their turns
    Then player 1's town lists "village_hall, barracks"
    And player 1's town queue reads ""

  Scenario: A second build while the queue is occupied is QueueBusy
    Given a 16x16 square-tile map
    And player 1 has 5000 scrap and 3000 cells
    When player 1 builds the barracks
    And player 1 tries to build the town_hall
    Then the build is rejected with QueueBusy

  Scenario: A queued prerequisite is not enough
    Given a 16x16 square-tile map
    And player 1 has 4000 scrap and 800 cells and 500 components
    When player 1 builds the town_hall
    And player 1 tries to build the capital
    Then the build is rejected with MissingPrerequisite
