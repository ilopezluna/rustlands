Feature: Towns over the wire
  Scenario: A player builds and recruits through the socket
    Given a live match with a 60-second per-turn timer
    When player 1 builds the barracks
    Then the snapshot lists player 1's town as "village_hall, barracks"
    When player 1 recruits 2 raiders
    Then the snapshot shows player 1's garrison holding "2 raiders"
    And player 1's stock reads 100 scrap, 140 cells
