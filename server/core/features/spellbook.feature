Feature: The hero's spell book (M19-T1)
  A hero owns a book: the spells it may cast. The battle board resolves a cast
  through one table and refuses anything the hero never learned, and the book
  rides the owner's hero view only.

  Scenario: A fresh hero knows the starter kit and nothing else
    Given a 36x36 square-tile map
    Then player 1's hero knows the spells "static_burst, overcharge"
    And player 1's hero does not know stormfront

  Scenario: Learning the same spell twice changes nothing
    Given a 36x36 square-tile map
    When player 1's hero learns stormfront twice
    Then player 1's hero knows 3 spells

  Scenario: A spell the hero never learned is refused on the board
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    And the attacker has 10 mana
    When the attacker casts spark at (1,5)
    Then the cast is rejected with UnknownSpell

  Scenario: A known spell's price comes from the table
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders"
    And the raiders are placed at (1,5)
    And the attacker has 10 mana
    When the attacker casts static_burst at (1,5)
    Then the attacker has 5 mana left

  Scenario: The book rides the owner's hero view only
    Given a 36x36 square-tile map
    And hero "Ash" of player 1 at (15,14) with 1500 movement points
    Then player 1's hero view lists spells "static_burst, overcharge"
    And player 2's view of player 1's hero lists no spells

  Scenario: The battle view serves only the casting side's book
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders"
    Then the attacker's spell list reads "static_burst, overcharge"
    And the defender's spell list reads ""
