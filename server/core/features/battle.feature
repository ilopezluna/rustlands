Feature: Battle board setup
  Scenario: Stacks deploy on opposite sides
    Given a battle with attacker stacks "10 riflemen; 6 archers" and defender stacks "5 raiders"
    Then "riflemen" stand in column 0
    And "archers" stand in column 0
    And "raiders" stand in column 14

  Scenario: Initiative queue sorts by speed, attackers first on ties
    Given a battle with attacker stacks "10 riflemen (speed 4); 6 archers (speed 3)" and defender stacks "5 raiders (speed 4); 3 wolves (speed 5)"
    Then the acting order of round 1 is "3 wolves, 10 riflemen, 5 raiders, 6 archers"
