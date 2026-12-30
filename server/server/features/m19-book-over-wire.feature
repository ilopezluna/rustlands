Feature: The book over the wire (M19-T1)
  The owner's snapshot carries the hero's spells, and the battle payload serves
  each spell with its price and aim so the client can build its bar.

  Scenario: A fresh hero's book reaches the owner
    Given a live match with a 60-second per-turn timer
    Then player 1's hero carries the spells "static_burst, overcharge" on the wire

  Scenario: The battle serves the book with prices and aims
    Given a live match with a 60-second per-turn timer
    When player 1 walks onto the seeded neutral at (5,2)
    Then a battle has started
    And the battle view lists the spell "static_burst" priced 5 aimed at enemy
    And the battle view lists the spell "overcharge" priced 3 aimed at friend

  # M19-T3: the guild is the only teacher, and its lesson reaches the socket.
  Scenario: A mage guild grows the book over the wire
    Given a live match with a 60-second per-turn timer
    When player 1 builds the mage_guild
    And player 1 ends their turn
    And player 2 ends their turn
    And player 1 ends their turn
    Then player 1's hero carries the spells "static_burst, overcharge, spark, stone_skin, mend, far_sight" on the wire

  # M19-T4: a map spell round-trips over the socket and the fog keeps it.
  Scenario: Far sight crosses the socket
    Given a live match with a 60-second per-turn timer
    When player 1 builds the mage_guild
    And player 1 ends their turn
    And player 2 ends their turn
    And player 1 casts far_sight on the map at (20,20)
    Then the snapshot marks (22,20) seen
    And player 1's hero carries 7 mana
