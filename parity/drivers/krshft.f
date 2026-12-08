      PROGRAM KRSHDR
C     Auto-generated bit-exact parity driver for KRSHFT (Rusty Etch).
      INTEGER CMN_MACHIN(2048)
      COMMON /MACHIN/ CMN_MACHIN
      INTEGER CMN_SYSTEM(2048)
      COMMON /SYSTEM/ CMN_SYSTEM
      INTEGER A_IWORD(2048)
      INTEGER A_N
      INTEGER KRSHFT, RES_VAL
      EXTERNAL KRSHFT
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
         A_IWORD(IDX_K) = 0
  103 CONTINUE
      A_IWORD(1) = 1
      A_IWORD(2) = 2
      A_IWORD(3) = 3
      A_IWORD(4) = 4
      A_IWORD(5) = 1
      A_IWORD(6) = 2
      A_IWORD(7) = 3
      A_IWORD(8) = 4
      A_IWORD(9) = 1
      A_IWORD(10) = 2
      A_IWORD(11) = 3
      A_IWORD(12) = 4
      A_IWORD(13) = 1
      A_IWORD(14) = 2
      A_IWORD(15) = 3
      A_IWORD(16) = 4
      A_IWORD(17) = 1
      A_IWORD(18) = 2
      A_IWORD(19) = 3
      A_IWORD(20) = 4
      A_IWORD(21) = 1
      A_IWORD(22) = 2
      A_IWORD(23) = 3
      A_IWORD(24) = 4
      A_IWORD(25) = 1
      A_IWORD(26) = 2
      A_IWORD(27) = 3
      A_IWORD(28) = 4
      A_IWORD(29) = 1
      A_IWORD(30) = 2
      A_IWORD(31) = 3
      A_IWORD(32) = 4
      A_N = 4
      RES_VAL = KRSHFT(A_IWORD, A_N)
      WRITE (6, 900) 1
      WRITE (6, 908) 'RET', 1, RES_VAL
      DO 104 IDX_K = 1, 2048
         IF (CMN_MACHIN(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'MACHIN', IDX_K, CMN_MACHIN(IDX_K)
         END IF
  104 CONTINUE
      DO 105 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  105 CONTINUE
C     ---- CASE 2 ----
      DO 106 IDX_K = 1, 2048
         CMN_MACHIN(IDX_K) = 0
  106 CONTINUE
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
      DO 107 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  107 CONTINUE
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
      DO 108 IDX_K = 1, 2048
         A_IWORD(IDX_K) = 0
  108 CONTINUE
      A_IWORD(1) = 4
      A_IWORD(2) = 1
      A_IWORD(3) = 2
      A_IWORD(4) = 3
      A_IWORD(5) = 4
      A_IWORD(6) = 1
      A_IWORD(7) = 2
      A_IWORD(8) = 3
      A_IWORD(9) = 4
      A_IWORD(10) = 1
      A_IWORD(11) = 2
      A_IWORD(12) = 3
      A_IWORD(13) = 4
      A_IWORD(14) = 1
      A_IWORD(15) = 2
      A_IWORD(16) = 3
      A_IWORD(17) = 4
      A_IWORD(18) = 1
      A_IWORD(19) = 2
      A_IWORD(20) = 3
      A_IWORD(21) = 4
      A_IWORD(22) = 1
      A_IWORD(23) = 2
      A_IWORD(24) = 3
      A_IWORD(25) = 4
      A_IWORD(26) = 1
      A_IWORD(27) = 2
      A_IWORD(28) = 3
      A_IWORD(29) = 4
      A_IWORD(30) = 1
      A_IWORD(31) = 2
      A_IWORD(32) = 3
      A_N = 3
      RES_VAL = KRSHFT(A_IWORD, A_N)
      WRITE (6, 900) 2
      WRITE (6, 908) 'RET', 1, RES_VAL
      DO 109 IDX_K = 1, 2048
         IF (CMN_MACHIN(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'MACHIN', IDX_K, CMN_MACHIN(IDX_K)
         END IF
  109 CONTINUE
      DO 110 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  110 CONTINUE
C     ---- CASE 3 ----
      DO 111 IDX_K = 1, 2048
         CMN_MACHIN(IDX_K) = 0
  111 CONTINUE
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
      DO 112 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  112 CONTINUE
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
      DO 113 IDX_K = 1, 2048
         A_IWORD(IDX_K) = 0
  113 CONTINUE
      A_IWORD(1) = 3
      A_IWORD(2) = 4
      A_IWORD(3) = 1
      A_IWORD(4) = 2
      A_IWORD(5) = 3
      A_IWORD(6) = 4
      A_IWORD(7) = 1
      A_IWORD(8) = 2
      A_IWORD(9) = 3
      A_IWORD(10) = 4
      A_IWORD(11) = 1
      A_IWORD(12) = 2
      A_IWORD(13) = 3
      A_IWORD(14) = 4
      A_IWORD(15) = 1
      A_IWORD(16) = 2
      A_IWORD(17) = 3
      A_IWORD(18) = 4
      A_IWORD(19) = 1
      A_IWORD(20) = 2
      A_IWORD(21) = 3
      A_IWORD(22) = 4
      A_IWORD(23) = 1
      A_IWORD(24) = 2
      A_IWORD(25) = 3
      A_IWORD(26) = 4
      A_IWORD(27) = 1
      A_IWORD(28) = 2
      A_IWORD(29) = 3
      A_IWORD(30) = 4
      A_IWORD(31) = 1
      A_IWORD(32) = 2
      A_N = 6
      RES_VAL = KRSHFT(A_IWORD, A_N)
      WRITE (6, 900) 3
      WRITE (6, 908) 'RET', 1, RES_VAL
      DO 114 IDX_K = 1, 2048
         IF (CMN_MACHIN(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'MACHIN', IDX_K, CMN_MACHIN(IDX_K)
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
