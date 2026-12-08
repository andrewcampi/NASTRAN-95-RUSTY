      PROGRAM A42ADR
C     Auto-generated bit-exact parity driver for A42A8 (Rusty Etch).
      INTEGER CMN_SYSTEM(2048)
      COMMON /SYSTEM/ CMN_SYSTEM
      REAL A_A
      REAL A_B
      REAL A_C(2048)
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  101 CONTINUE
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
      A_A = -0.750000E0
      A_B = -2.500000E0
      DO 102 IDX_K = 1, 2048
         A_C(IDX_K) = 0.0E0
  102 CONTINUE
      A_C(1) = 2.000000E0
      A_C(2) = -3.000000E0
      A_C(3) = 2.500000E0
      A_C(4) = -1.000000E0
      A_C(5) = 0.750000E0
      A_C(6) = -1.500000E0
      A_C(7) = -3.250000E0
      A_C(8) = -3.000000E0
      A_C(9) = 1.000000E0
      A_C(10) = 1.250000E0
      A_C(11) = -3.500000E0
      A_C(12) = 0.250000E0
      A_C(13) = -1.750000E0
      A_C(14) = 3.750000E0
      A_C(15) = 3.750000E0
      A_C(16) = 2.250000E0
      A_C(17) = 1.500000E0
      A_C(18) = -2.500000E0
      A_C(19) = -3.250000E0
      A_C(20) = -2.750000E0
      A_C(21) = -0.500000E0
      A_C(22) = -3.500000E0
      A_C(23) = 0.500000E0
      A_C(24) = 0.500000E0
      A_C(25) = -0.250000E0
      A_C(26) = 3.750000E0
      A_C(27) = -0.750000E0
      A_C(28) = 1.750000E0
      A_C(29) = 2.250000E0
      A_C(30) = -1.250000E0
      A_C(31) = -2.000000E0
      A_C(32) = -1.500000E0
      CALL A42A8(A_A, A_B, A_C)
      WRITE (6, 900) 1
      WRITE (6, 908) 'A', 1, A_A
      DO 103 IDX_K = 1, 2048
         IF (A_C(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'C', IDX_K, A_C(IDX_K)
         END IF
  103 CONTINUE
      DO 104 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  104 CONTINUE
C     ---- CASE 2 ----
      DO 105 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  105 CONTINUE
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
      A_A = 3.500000E0
      A_B = 2.000000E0
      DO 106 IDX_K = 1, 2048
         A_C(IDX_K) = 0.0E0
  106 CONTINUE
      A_C(1) = 0.000000E0
      A_C(2) = 0.000000E0
      A_C(3) = 0.000000E0
      A_C(4) = 1.250000E0
      A_C(5) = -1.250000E0
      A_C(6) = 2.000000E0
      A_C(7) = 3.750000E0
      A_C(8) = -3.500000E0
      A_C(9) = -0.500000E0
      A_C(10) = 0.750000E0
      A_C(11) = 0.000000E0
      A_C(12) = 3.750000E0
      A_C(13) = 0.250000E0
      A_C(14) = -1.000000E0
      A_C(15) = 2.500000E0
      A_C(16) = -1.500000E0
      A_C(17) = 0.500000E0
      A_C(18) = -1.000000E0
      A_C(19) = -2.500000E0
      A_C(20) = 3.250000E0
      A_C(21) = -3.250000E0
      A_C(22) = 1.000000E0
      A_C(23) = 3.000000E0
      A_C(24) = -2.750000E0
      A_C(25) = 0.000000E0
      A_C(26) = -2.000000E0
      A_C(27) = 1.500000E0
      A_C(28) = -2.250000E0
      A_C(29) = 1.250000E0
      A_C(30) = 1.000000E0
      A_C(31) = -1.000000E0
      A_C(32) = 1.000000E0
      CALL A42A8(A_A, A_B, A_C)
      WRITE (6, 900) 2
      WRITE (6, 908) 'A', 1, A_A
      DO 107 IDX_K = 1, 2048
         IF (A_C(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'C', IDX_K, A_C(IDX_K)
         END IF
  107 CONTINUE
      DO 108 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  108 CONTINUE
C     ---- CASE 3 ----
      DO 109 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  109 CONTINUE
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
      A_A = 2.750000E0
      A_B = 3.000000E0
      DO 110 IDX_K = 1, 2048
         A_C(IDX_K) = 0.0E0
  110 CONTINUE
      A_C(1) = -1.750000E0
      A_C(2) = 0.750000E0
      A_C(3) = -1.500000E0
      A_C(4) = 1.750000E0
      A_C(5) = 2.500000E0
      A_C(6) = 1.750000E0
      A_C(7) = -2.500000E0
      A_C(8) = -2.500000E0
      A_C(9) = 3.000000E0
      A_C(10) = -3.250000E0
      A_C(11) = 0.750000E0
      A_C(12) = -1.500000E0
      A_C(13) = 2.750000E0
      A_C(14) = 3.250000E0
      A_C(15) = 3.000000E0
      A_C(16) = 0.750000E0
      A_C(17) = -0.250000E0
      A_C(18) = -3.500000E0
      A_C(19) = -2.750000E0
      A_C(20) = 3.750000E0
      A_C(21) = -3.000000E0
      A_C(22) = 2.250000E0
      A_C(23) = -0.750000E0
      A_C(24) = -0.750000E0
      A_C(25) = 2.500000E0
      A_C(26) = 1.000000E0
      A_C(27) = -2.250000E0
      A_C(28) = 2.000000E0
      A_C(29) = 1.000000E0
      A_C(30) = -0.250000E0
      A_C(31) = -3.000000E0
      A_C(32) = -3.000000E0
      CALL A42A8(A_A, A_B, A_C)
      WRITE (6, 900) 3
      WRITE (6, 908) 'A', 1, A_A
      DO 111 IDX_K = 1, 2048
         IF (A_C(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'C', IDX_K, A_C(IDX_K)
         END IF
  111 CONTINUE
      DO 112 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  112 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
