      PROGRAM DSUPDR
C     Auto-generated bit-exact parity driver for DSUPKC (Rusty Etch).
      INTEGER CMN_SYSTEM(2048)
      COMMON /SYSTEM/ CMN_SYSTEM
      INTEGER A_ITIN
      INTEGER A_ITOUT
      REAL A_A(2048)
      REAL A_B(2048)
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
      A_ITIN = 1
      A_ITOUT = 1
      DO 102 IDX_K = 1, 2048
         A_A(IDX_K) = 0.0E0
  102 CONTINUE
      A_A(1) = -2.500000E0
      A_A(2) = -0.750000E0
      A_A(3) = 3.500000E0
      A_A(4) = -0.500000E0
      A_A(5) = 3.250000E0
      A_A(6) = 1.250000E0
      A_A(7) = 1.250000E0
      A_A(8) = -2.500000E0
      A_A(9) = -3.500000E0
      A_A(10) = 1.250000E0
      A_A(11) = 1.750000E0
      A_A(12) = 3.500000E0
      A_A(13) = 1.250000E0
      A_A(14) = 2.750000E0
      A_A(15) = 0.250000E0
      A_A(16) = 0.250000E0
      A_A(17) = -0.750000E0
      A_A(18) = -2.250000E0
      A_A(19) = -3.000000E0
      A_A(20) = -1.250000E0
      A_A(21) = 1.750000E0
      A_A(22) = -1.250000E0
      A_A(23) = 2.250000E0
      A_A(24) = 0.500000E0
      A_A(25) = 2.000000E0
      A_A(26) = 2.500000E0
      A_A(27) = -3.500000E0
      A_A(28) = 0.250000E0
      A_A(29) = -0.500000E0
      A_A(30) = 3.000000E0
      A_A(31) = -3.500000E0
      A_A(32) = 0.250000E0
      DO 103 IDX_K = 1, 2048
         A_B(IDX_K) = 0.0E0
  103 CONTINUE
      A_B(1) = 1.750000E0
      A_B(2) = 0.250000E0
      A_B(3) = 2.000000E0
      A_B(4) = -3.250000E0
      A_B(5) = -3.500000E0
      A_B(6) = 1.500000E0
      A_B(7) = -1.750000E0
      A_B(8) = -3.500000E0
      A_B(9) = -2.500000E0
      A_B(10) = 0.250000E0
      A_B(11) = -2.500000E0
      A_B(12) = -3.000000E0
      A_B(13) = 3.500000E0
      A_B(14) = 1.000000E0
      A_B(15) = 2.000000E0
      A_B(16) = -3.500000E0
      A_B(17) = 2.000000E0
      A_B(18) = 3.250000E0
      A_B(19) = 0.750000E0
      A_B(20) = -1.250000E0
      A_B(21) = 2.500000E0
      A_B(22) = -3.000000E0
      A_B(23) = -2.500000E0
      A_B(24) = 0.250000E0
      A_B(25) = 3.750000E0
      A_B(26) = 1.750000E0
      A_B(27) = 0.250000E0
      A_B(28) = 0.750000E0
      A_B(29) = 3.250000E0
      A_B(30) = 1.000000E0
      A_B(31) = -2.000000E0
      A_B(32) = -1.250000E0
      CALL DSUPKC(A_ITIN, A_ITOUT, A_A, A_B)
      WRITE (6, 900) 1
      DO 104 IDX_K = 1, 2048
         IF (A_B(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'B', IDX_K, A_B(IDX_K)
         END IF
  104 CONTINUE
      DO 105 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  105 CONTINUE
C     ---- CASE 2 ----
      DO 106 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  106 CONTINUE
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
      A_ITIN = 1
      A_ITOUT = 1
      DO 107 IDX_K = 1, 2048
         A_A(IDX_K) = 0.0E0
  107 CONTINUE
      A_A(1) = 0.000000E0
      A_A(2) = 0.000000E0
      A_A(3) = 0.000000E0
      A_A(4) = -2.000000E0
      A_A(5) = 1.000000E0
      A_A(6) = -1.000000E0
      A_A(7) = 2.250000E0
      A_A(8) = 1.250000E0
      A_A(9) = 0.500000E0
      A_A(10) = 3.000000E0
      A_A(11) = -3.500000E0
      A_A(12) = -3.750000E0
      A_A(13) = -2.000000E0
      A_A(14) = -3.250000E0
      A_A(15) = -0.750000E0
      A_A(16) = 1.000000E0
      A_A(17) = 0.250000E0
      A_A(18) = -2.000000E0
      A_A(19) = -3.000000E0
      A_A(20) = 0.000000E0
      A_A(21) = 2.250000E0
      A_A(22) = -3.500000E0
      A_A(23) = -1.500000E0
      A_A(24) = -0.500000E0
      A_A(25) = 3.250000E0
      A_A(26) = -2.000000E0
      A_A(27) = -3.250000E0
      A_A(28) = 1.000000E0
      A_A(29) = 2.500000E0
      A_A(30) = 1.500000E0
      A_A(31) = -2.500000E0
      A_A(32) = -2.500000E0
      DO 108 IDX_K = 1, 2048
         A_B(IDX_K) = 0.0E0
  108 CONTINUE
      A_B(1) = 0.000000E0
      A_B(2) = 0.000000E0
      A_B(3) = 0.000000E0
      A_B(4) = 1.000000E0
      A_B(5) = -2.000000E0
      A_B(6) = 3.250000E0
      A_B(7) = 1.250000E0
      A_B(8) = -1.250000E0
      A_B(9) = 2.500000E0
      A_B(10) = 0.750000E0
      A_B(11) = -3.750000E0
      A_B(12) = 3.500000E0
      A_B(13) = 0.000000E0
      A_B(14) = 2.750000E0
      A_B(15) = 1.000000E0
      A_B(16) = 1.500000E0
      A_B(17) = 2.500000E0
      A_B(18) = 0.500000E0
      A_B(19) = 1.500000E0
      A_B(20) = 3.750000E0
      A_B(21) = 0.750000E0
      A_B(22) = 3.000000E0
      A_B(23) = 0.500000E0
      A_B(24) = -3.000000E0
      A_B(25) = -2.000000E0
      A_B(26) = -1.750000E0
      A_B(27) = 3.750000E0
      A_B(28) = -3.500000E0
      A_B(29) = 3.500000E0
      A_B(30) = -2.000000E0
      A_B(31) = 2.250000E0
      A_B(32) = -0.500000E0
      CALL DSUPKC(A_ITIN, A_ITOUT, A_A, A_B)
      WRITE (6, 900) 2
      DO 109 IDX_K = 1, 2048
         IF (A_B(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'B', IDX_K, A_B(IDX_K)
         END IF
  109 CONTINUE
      DO 110 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  110 CONTINUE
C     ---- CASE 3 ----
      DO 111 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  111 CONTINUE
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
      A_ITIN = 1
      A_ITOUT = 1
      DO 112 IDX_K = 1, 2048
         A_A(IDX_K) = 0.0E0
  112 CONTINUE
      A_A(1) = -0.500000E0
      A_A(2) = -0.750000E0
      A_A(3) = -3.000000E0
      A_A(4) = 0.250000E0
      A_A(5) = -1.250000E0
      A_A(6) = -3.500000E0
      A_A(7) = -1.000000E0
      A_A(8) = 3.250000E0
      A_A(9) = 3.250000E0
      A_A(10) = -3.500000E0
      A_A(11) = 1.000000E0
      A_A(12) = 3.000000E0
      A_A(13) = -2.250000E0
      A_A(14) = 0.750000E0
      A_A(15) = -3.250000E0
      A_A(16) = -2.250000E0
      A_A(17) = -2.250000E0
      A_A(18) = -1.500000E0
      A_A(19) = 2.250000E0
      A_A(20) = -3.500000E0
      A_A(21) = -0.750000E0
      A_A(22) = 3.250000E0
      A_A(23) = 0.500000E0
      A_A(24) = 0.750000E0
      A_A(25) = 2.500000E0
      A_A(26) = 0.750000E0
      A_A(27) = -0.500000E0
      A_A(28) = -2.250000E0
      A_A(29) = 2.750000E0
      A_A(30) = 0.750000E0
      A_A(31) = -3.750000E0
      A_A(32) = 0.750000E0
      DO 113 IDX_K = 1, 2048
         A_B(IDX_K) = 0.0E0
  113 CONTINUE
      A_B(1) = -0.750000E0
      A_B(2) = 3.250000E0
      A_B(3) = -1.500000E0
      A_B(4) = -3.250000E0
      A_B(5) = 0.250000E0
      A_B(6) = 0.750000E0
      A_B(7) = 0.750000E0
      A_B(8) = -3.000000E0
      A_B(9) = 2.750000E0
      A_B(10) = 1.000000E0
      A_B(11) = -2.500000E0
      A_B(12) = 0.500000E0
      A_B(13) = 2.500000E0
      A_B(14) = -0.250000E0
      A_B(15) = -3.750000E0
      A_B(16) = 3.500000E0
      A_B(17) = 3.750000E0
      A_B(18) = -1.000000E0
      A_B(19) = -0.500000E0
      A_B(20) = -3.500000E0
      A_B(21) = -1.500000E0
      A_B(22) = -3.750000E0
      A_B(23) = 0.500000E0
      A_B(24) = -2.000000E0
      A_B(25) = -3.250000E0
      A_B(26) = 0.250000E0
      A_B(27) = -1.500000E0
      A_B(28) = 0.250000E0
      A_B(29) = 3.250000E0
      A_B(30) = -1.000000E0
      A_B(31) = -3.250000E0
      A_B(32) = -3.000000E0
      CALL DSUPKC(A_ITIN, A_ITOUT, A_A, A_B)
      WRITE (6, 900) 3
      DO 114 IDX_K = 1, 2048
         IF (A_B(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'B', IDX_K, A_B(IDX_K)
         END IF
  114 CONTINUE
      DO 115 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  115 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
