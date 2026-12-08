      PROGRAM INT2DR
C     Auto-generated bit-exact parity driver for INT2A8 (Rusty Etch).
      INTEGER CMN_MACHIN(2048)
      COMMON /MACHIN/ CMN_MACHIN
      INTEGER CMN_SYSTEM(2048)
      COMMON /SYSTEM/ CMN_SYSTEM
      REAL A_X(2048)
      INTEGER A_A8(2048)
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_MACHIN(IDX_K) = 0
  101 CONTINUE
      CMN_MACHIN(1) = 2
      CMN_MACHIN(2) = 3
      CMN_MACHIN(3) = 4
      CMN_MACHIN(4) = 1
      CMN_MACHIN(5) = 2
      CMN_MACHIN(6) = 3
      CMN_MACHIN(7) = 4
      CMN_MACHIN(8) = 1
      CMN_MACHIN(9) = 2
      CMN_MACHIN(10) = 3
      CMN_MACHIN(11) = 4
      CMN_MACHIN(12) = 1
      CMN_MACHIN(13) = 2
      CMN_MACHIN(14) = 3
      CMN_MACHIN(15) = 4
      CMN_MACHIN(16) = 1
      DO 102 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  102 CONTINUE
      CMN_SYSTEM(2) = 6
      CMN_SYSTEM(46) = 30030011
      CMN_SYSTEM(47) = 40060022
      CMN_SYSTEM(48) = 50090030
      CMN_SYSTEM(49) = 20120041
      CMN_SYSTEM(50) = 30150002
      CMN_SYSTEM(51) = 40180010
      CMN_SYSTEM(52) = 50210021
      CMN_SYSTEM(53) = 20240032
      CMN_SYSTEM(54) = 30270040
      DO 103 IDX_K = 1, 2048
         A_X(IDX_K) = 0.0E0
  103 CONTINUE
      A_X(1) = 1.250000E0
      A_X(2) = -2.250000E0
      A_X(3) = -0.750000E0
      A_X(4) = -1.000000E0
      A_X(5) = 3.000000E0
      A_X(6) = -2.250000E0
      A_X(7) = 1.750000E0
      A_X(8) = 1.750000E0
      A_X(9) = 1.500000E0
      A_X(10) = 2.000000E0
      A_X(11) = -1.500000E0
      A_X(12) = -1.250000E0
      A_X(13) = 2.500000E0
      A_X(14) = -3.250000E0
      A_X(15) = -2.000000E0
      A_X(16) = -2.500000E0
      A_X(17) = -1.750000E0
      A_X(18) = -2.250000E0
      A_X(19) = -2.750000E0
      A_X(20) = -0.250000E0
      A_X(21) = 2.750000E0
      A_X(22) = 3.500000E0
      A_X(23) = 3.500000E0
      A_X(24) = -2.250000E0
      A_X(25) = 3.000000E0
      A_X(26) = -3.500000E0
      A_X(27) = -0.500000E0
      A_X(28) = 0.250000E0
      A_X(29) = 1.500000E0
      A_X(30) = 1.250000E0
      A_X(31) = -3.250000E0
      A_X(32) = -2.000000E0
      DO 104 IDX_K = 1, 2048
         A_A8(IDX_K) = 0
  104 CONTINUE
      A_A8(1) = 1
      A_A8(2) = 2
      A_A8(3) = 3
      A_A8(4) = 4
      A_A8(5) = 1
      A_A8(6) = 2
      A_A8(7) = 3
      A_A8(8) = 4
      A_A8(9) = 1
      A_A8(10) = 2
      A_A8(11) = 3
      A_A8(12) = 4
      A_A8(13) = 1
      A_A8(14) = 2
      A_A8(15) = 3
      A_A8(16) = 4
      A_A8(17) = 1
      A_A8(18) = 2
      A_A8(19) = 3
      A_A8(20) = 4
      A_A8(21) = 1
      A_A8(22) = 2
      A_A8(23) = 3
      A_A8(24) = 4
      A_A8(25) = 1
      A_A8(26) = 2
      A_A8(27) = 3
      A_A8(28) = 4
      A_A8(29) = 1
      A_A8(30) = 2
      A_A8(31) = 3
      A_A8(32) = 4
      CALL INT2A8(A_X, A_A8, *105)
      RET_ALT = 0
      GO TO 106
  105 RET_ALT = 1
      GO TO 106
  106 CONTINUE
      WRITE (6, 900) 1
      WRITE (6, 908) 'ALTRET', 1, RET_ALT
      DO 107 IDX_K = 1, 2048
         IF (A_A8(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'A8', IDX_K, A_A8(IDX_K)
         END IF
  107 CONTINUE
      DO 108 IDX_K = 1, 2048
         IF (CMN_MACHIN(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'MACHIN', IDX_K, CMN_MACHIN(IDX_K)
         END IF
  108 CONTINUE
      DO 109 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  109 CONTINUE
C     ---- CASE 2 ----
      DO 110 IDX_K = 1, 2048
         CMN_MACHIN(IDX_K) = 0
  110 CONTINUE
      CMN_MACHIN(1) = 1
      CMN_MACHIN(2) = 2
      CMN_MACHIN(3) = 3
      CMN_MACHIN(4) = 4
      CMN_MACHIN(5) = 1
      CMN_MACHIN(6) = 2
      CMN_MACHIN(7) = 3
      CMN_MACHIN(8) = 4
      CMN_MACHIN(9) = 1
      CMN_MACHIN(10) = 2
      CMN_MACHIN(11) = 3
      CMN_MACHIN(12) = 4
      CMN_MACHIN(13) = 1
      CMN_MACHIN(14) = 2
      CMN_MACHIN(15) = 3
      CMN_MACHIN(16) = 4
      DO 111 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  111 CONTINUE
      CMN_SYSTEM(2) = 6
      CMN_SYSTEM(46) = 40030021
      CMN_SYSTEM(47) = 50060032
      CMN_SYSTEM(48) = 20090040
      CMN_SYSTEM(49) = 30120001
      CMN_SYSTEM(50) = 40150012
      CMN_SYSTEM(51) = 50180020
      CMN_SYSTEM(52) = 20210031
      CMN_SYSTEM(53) = 30240042
      CMN_SYSTEM(54) = 40270000
      DO 112 IDX_K = 1, 2048
         A_X(IDX_K) = 0.0E0
  112 CONTINUE
      A_X(1) = 2.500000E0
      A_X(2) = -1.000000E0
      A_X(3) = -1.250000E0
      A_X(4) = 1.250000E0
      A_X(5) = 2.750000E0
      A_X(6) = 2.000000E0
      A_X(7) = 3.500000E0
      A_X(8) = 1.250000E0
      A_X(9) = 2.500000E0
      A_X(10) = 3.500000E0
      A_X(11) = -0.750000E0
      A_X(12) = -1.500000E0
      A_X(13) = 1.000000E0
      A_X(14) = -3.750000E0
      A_X(15) = -2.500000E0
      A_X(16) = -2.750000E0
      A_X(17) = -0.750000E0
      A_X(18) = 0.750000E0
      A_X(19) = 3.000000E0
      A_X(20) = 1.500000E0
      A_X(21) = -2.250000E0
      A_X(22) = -2.000000E0
      A_X(23) = 2.500000E0
      A_X(24) = 0.250000E0
      A_X(25) = -1.500000E0
      A_X(26) = -0.250000E0
      A_X(27) = -3.500000E0
      A_X(28) = -3.750000E0
      A_X(29) = -2.250000E0
      A_X(30) = 0.750000E0
      A_X(31) = -0.750000E0
      A_X(32) = -0.750000E0
      DO 113 IDX_K = 1, 2048
         A_A8(IDX_K) = 0
  113 CONTINUE
      A_A8(1) = 4
      A_A8(2) = 1
      A_A8(3) = 2
      A_A8(4) = 3
      A_A8(5) = 4
      A_A8(6) = 1
      A_A8(7) = 2
      A_A8(8) = 3
      A_A8(9) = 4
      A_A8(10) = 1
      A_A8(11) = 2
      A_A8(12) = 3
      A_A8(13) = 4
      A_A8(14) = 1
      A_A8(15) = 2
      A_A8(16) = 3
      A_A8(17) = 4
      A_A8(18) = 1
      A_A8(19) = 2
      A_A8(20) = 3
      A_A8(21) = 4
      A_A8(22) = 1
      A_A8(23) = 2
      A_A8(24) = 3
      A_A8(25) = 4
      A_A8(26) = 1
      A_A8(27) = 2
      A_A8(28) = 3
      A_A8(29) = 4
      A_A8(30) = 1
      A_A8(31) = 2
      A_A8(32) = 3
      CALL INT2A8(A_X, A_A8, *114)
      RET_ALT = 0
      GO TO 115
  114 RET_ALT = 1
      GO TO 115
  115 CONTINUE
      WRITE (6, 900) 2
      WRITE (6, 908) 'ALTRET', 1, RET_ALT
      DO 116 IDX_K = 1, 2048
         IF (A_A8(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'A8', IDX_K, A_A8(IDX_K)
         END IF
  116 CONTINUE
      DO 117 IDX_K = 1, 2048
         IF (CMN_MACHIN(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'MACHIN', IDX_K, CMN_MACHIN(IDX_K)
         END IF
  117 CONTINUE
      DO 118 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  118 CONTINUE
C     ---- CASE 3 ----
      DO 119 IDX_K = 1, 2048
         CMN_MACHIN(IDX_K) = 0
  119 CONTINUE
      CMN_MACHIN(1) = 4
      CMN_MACHIN(2) = 1
      CMN_MACHIN(3) = 2
      CMN_MACHIN(4) = 3
      CMN_MACHIN(5) = 4
      CMN_MACHIN(6) = 1
      CMN_MACHIN(7) = 2
      CMN_MACHIN(8) = 3
      CMN_MACHIN(9) = 4
      CMN_MACHIN(10) = 1
      CMN_MACHIN(11) = 2
      CMN_MACHIN(12) = 3
      CMN_MACHIN(13) = 4
      CMN_MACHIN(14) = 1
      CMN_MACHIN(15) = 2
      CMN_MACHIN(16) = 3
      DO 120 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  120 CONTINUE
      CMN_SYSTEM(2) = 6
      CMN_SYSTEM(46) = 50030031
      CMN_SYSTEM(47) = 20060042
      CMN_SYSTEM(48) = 30090000
      CMN_SYSTEM(49) = 40120011
      CMN_SYSTEM(50) = 50150022
      CMN_SYSTEM(51) = 20180030
      CMN_SYSTEM(52) = 30210041
      CMN_SYSTEM(53) = 40240002
      CMN_SYSTEM(54) = 50270010
      DO 121 IDX_K = 1, 2048
         A_X(IDX_K) = 0.0E0
  121 CONTINUE
      A_X(1) = -3.750000E0
      A_X(2) = -0.250000E0
      A_X(3) = 3.500000E0
      A_X(4) = 1.500000E0
      A_X(5) = 1.250000E0
      A_X(6) = -1.000000E0
      A_X(7) = 2.500000E0
      A_X(8) = 0.750000E0
      A_X(9) = -0.500000E0
      A_X(10) = -1.750000E0
      A_X(11) = -1.000000E0
      A_X(12) = -0.500000E0
      A_X(13) = 1.250000E0
      A_X(14) = -3.750000E0
      A_X(15) = 1.250000E0
      A_X(16) = 2.500000E0
      A_X(17) = -0.250000E0
      A_X(18) = -3.000000E0
      A_X(19) = -0.750000E0
      A_X(20) = 0.750000E0
      A_X(21) = -1.500000E0
      A_X(22) = -3.000000E0
      A_X(23) = -0.250000E0
      A_X(24) = 2.500000E0
      A_X(25) = 2.750000E0
      A_X(26) = -2.000000E0
      A_X(27) = 2.500000E0
      A_X(28) = 3.250000E0
      A_X(29) = 0.500000E0
      A_X(30) = 3.000000E0
      A_X(31) = 0.750000E0
      A_X(32) = -0.500000E0
      DO 122 IDX_K = 1, 2048
         A_A8(IDX_K) = 0
  122 CONTINUE
      A_A8(1) = 3
      A_A8(2) = 4
      A_A8(3) = 1
      A_A8(4) = 2
      A_A8(5) = 3
      A_A8(6) = 4
      A_A8(7) = 1
      A_A8(8) = 2
      A_A8(9) = 3
      A_A8(10) = 4
      A_A8(11) = 1
      A_A8(12) = 2
      A_A8(13) = 3
      A_A8(14) = 4
      A_A8(15) = 1
      A_A8(16) = 2
      A_A8(17) = 3
      A_A8(18) = 4
      A_A8(19) = 1
      A_A8(20) = 2
      A_A8(21) = 3
      A_A8(22) = 4
      A_A8(23) = 1
      A_A8(24) = 2
      A_A8(25) = 3
      A_A8(26) = 4
      A_A8(27) = 1
      A_A8(28) = 2
      A_A8(29) = 3
      A_A8(30) = 4
      A_A8(31) = 1
      A_A8(32) = 2
      CALL INT2A8(A_X, A_A8, *123)
      RET_ALT = 0
      GO TO 124
  123 RET_ALT = 1
      GO TO 124
  124 CONTINUE
      WRITE (6, 900) 3
      WRITE (6, 908) 'ALTRET', 1, RET_ALT
      DO 125 IDX_K = 1, 2048
         IF (A_A8(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'A8', IDX_K, A_A8(IDX_K)
         END IF
  125 CONTINUE
      DO 126 IDX_K = 1, 2048
         IF (CMN_MACHIN(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'MACHIN', IDX_K, CMN_MACHIN(IDX_K)
         END IF
  126 CONTINUE
      DO 127 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  127 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
