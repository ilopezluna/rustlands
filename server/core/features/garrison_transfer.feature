Feature: Garrison transfer dialog (M11-T2)
  A hero standing in their own town moves stacks both ways: whole stacks or a
  split count, always merged by kind on arrival.

  Scenario: Splitting a stack leaves the rest in the army
    Given a 36x36 square-tile map
    And hero "Ash" of player 1 with army "10 riflemen; 4 archers"
    And hero "Ash" at (0,0) with 1000 movement points
    When player 1 moves 3 archers from the army to the garrison
    Then the army of "Ash" reads "10 riflemen; 1 archers"
    And player 1's town garrison reads "3 archers"

  Scenario: Whole-stack transfers merge by kind, with no phantom stacks
    Given a 36x36 square-tile map
    And hero "Ash" of player 1 with army "10 riflemen; 4 archers"
    And hero "Ash" at (0,0) with 1000 movement points
    When player 1 moves 2 archers from the army to the garrison
    And player 1 moves all archers from the army to the garrison
    Then the army of "Ash" reads "10 riflemen"
    And player 1's town garrison reads "4 archers"

  Scenario: The last hero stack may leave, emptying the army
    Given a 36x36 square-tile map
    And hero "Ash" of player 1 with army "10 riflemen; 4 archers"
    And hero "Ash" at (0,0) with 1000 movement points
    When player 1 moves all riflemen from the army to the garrison
    And player 1 moves all archers from the army to the garrison
    Then the army of "Ash" reads ""
    And player 1's town garrison reads "10 riflemen; 4 archers"

  Scenario: Garrison units join the army, merged by kind
    Given a 36x36 square-tile map
    And hero "Ash" of player 1 with army "10 riflemen; 4 archers"
    And hero "Ash" at (0,0) with 1000 movement points
    And player 1's town garrison holds 8 raiders
    When player 1 moves 3 raiders from the garrison to the army
    Then the army of "Ash" reads "10 riflemen; 4 archers; 3 raiders"
    And player 1's town garrison reads "5 raiders"

  Scenario: A transfer outside the own town is NotInTown
    Given a 36x36 square-tile map
    And hero "Ash" of player 1 with army "10 riflemen; 4 archers"
    And hero "Ash" at (2,0) with 1000 movement points
    When player 1 tries to move 1 archers from the army to the garrison
    Then the transfer is rejected with NotInTown

  Scenario: A zero count is a no-op
    Given a 36x36 square-tile map
    And hero "Ash" of player 1 with army "10 riflemen; 4 archers"
    And hero "Ash" at (0,0) with 1000 movement points
    When player 1 moves 0 archers from the army to the garrison
    Then the army of "Ash" reads "10 riflemen; 4 archers"
    And player 1's town garrison reads ""

  Scenario: An unknown unit kind is UnknownUnit
    Given a 36x36 square-tile map
    And hero "Ash" of player 1 with army "10 riflemen; 4 archers"
    And hero "Ash" at (0,0) with 1000 movement points
    When player 1 tries to move 1 dragon from the army to the garrison
    Then the transfer is rejected with UnknownUnit
