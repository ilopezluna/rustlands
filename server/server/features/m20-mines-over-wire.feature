Feature: The mines over the wire (M20-T1)
  The snapshot carries the mines this seat has seen, a walk onto one flips its
  owner, and the day rollover pays it into the stock.

  Scenario: A mine reaches the owner and pays every day
    Given a live match with a 60-second per-turn timer
    When player 1 moves onto (1,4)
    Then the snapshot lists the mine at (1,7) as unowned
    When player 1 moves onto (1,7)
    Then the snapshot lists the mine at (1,7) as player 1
    When player 1 ends their turn
    And player 2 ends their turn
    # Day 1 starts on 500 scrap / 400 cells; the hall adds 100 cells, the mine 2 scrap.
    Then player 1's stock reads 502 scrap, 500 cells
