Feature: The machines of war (M30-T1, M30-T2)
  A carried machine fires once a round without being a stack: the ballista at the
  enemy's biggest pile, the catapult at a wall.

  Scenario: A carried ballista fires every round
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders"
    When the attacker carries a ballista
    And a round ends
    Then the raiders have taken ballista damage

  Scenario: No machine, no shot
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders"
    And a round ends
    Then the raiders took no ballista damage

  Scenario: A catapult breaks a wall
    Given a battle with attacker stacks "10 riflemen" and defender stacks "10 raiders"
    And the defender holds a fort
    When the attacker carries a catapult
    # 60 hp a segment against 50 a round: the second round opens it.
    And a round ends
    And a round ends
    Then a wall segment is down
