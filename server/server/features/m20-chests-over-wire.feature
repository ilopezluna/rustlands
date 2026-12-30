Feature: The chests over the wire (M20-T2)
  A walk onto a chest stops the hero and puts the question on the owner's
  snapshot only; the pick clears it and pays.

  Scenario: A chest asks the owner and pays the pick
    Given a live match with a 60-second per-turn timer
    When player 1 moves onto (3,1)
    Then the snapshot offers player 1 a chest of 500 scrap or 300 xp
    When player 1 picks the chest's option 0
    Then player 1's stock reads 1000 scrap, 400 cells
    And the snapshot offers no chest

  Scenario: The experience pick raises the hero
    Given a live match with a 60-second per-turn timer
    When player 1 moves onto (3,1)
    Then the snapshot offers player 1 a chest of 500 scrap or 300 xp
    When player 1 picks the chest's option 1
    Then player 1's hero is on 300 XP
    And the snapshot offers no chest
