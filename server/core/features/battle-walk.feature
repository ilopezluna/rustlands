Feature: Walking on the board
  Scenario: A stack walks up to its speed
    Given a battle with attacker stacks "10 riflemen (speed 4)" and defender stacks "5 raiders"
    And the raiders are placed at (14,5)
    When the riflemen walk to (4,5)
    Then "riflemen" stand at (4,5)

  Scenario: Walking beyond speed is rejected
    Given a battle with attacker stacks "10 riflemen (speed 4)" and defender stacks "5 raiders"
    And the raiders are placed at (14,5)
    When the riflemen try to walk to (13,5)
    Then the walk is rejected with TooFar
