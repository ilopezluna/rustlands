Feature: Towns over the wire

  Scenario: A player queues a build, waits the day, and recruits through the socket
    Given a live match with a 60-second per-turn timer
    When player 1 builds the barracks
    Then the snapshot lists player 1's town as "village_hall"
    And the snapshot lists player 1's queue as "barracks"
    When player 1 ends their turn
    And player 2 ends their turn
    Then the snapshot lists player 1's town as "village_hall, barracks"
    And the snapshot lists player 1's queue as ""
    # M24-T1: player 1 is the Settlers seat, so its barracks sell riflemen.
    When player 1 recruits 2 riflemen
    Then the snapshot shows player 1's garrison holding "2 riflemen"
    And player 1's stock reads 100 scrap, 240 cells

  Scenario: A garrison transfer moves a split stack out of the army and back
    Given a live match with a 60-second per-turn timer
    When player 1 moves 4 riflemen from the army to the garrison
    Then the snapshot shows player 1's garrison holding "4 riflemen"
    And player 1's army reads "6 riflemen; 4 archers"
    When player 1 moves 4 riflemen from the garrison to the army
    Then player 1's army reads "10 riflemen; 4 archers"
    And the snapshot shows player 1's garrison holding ""
