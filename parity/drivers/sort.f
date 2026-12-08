      PROGRAM SORTDR
C     Auto-generated bit-exact parity driver for SORT (Rusty Etch).
      INTEGER CMN_MACHIN(2048)
      COMMON /MACHIN/ CMN_MACHIN
      INTEGER CMN_SYSTEM(2048)
      COMMON /SYSTEM/ CMN_SYSTEM
      INTEGER CMN_TWO(2048)
      COMMON /TWO/ CMN_TWO
      INTEGER A_IDUM
      INTEGER A_JDUM
      INTEGER A_NR
      INTEGER A_KEYWD
      INTEGER A_Z(2048)
      INTEGER A_NWDS
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_MACHIN(IDX_K) = 1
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
         CMN_SYSTEM(IDX_K) = 1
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
         CMN_TWO(IDX_K) = 1
  103 CONTINUE
      CMN_TWO(1) = 2
      CMN_TWO(2) = 3
      CMN_TWO(3) = 4
      CMN_TWO(4) = 1
      CMN_TWO(5) = 2
      CMN_TWO(6) = 3
      CMN_TWO(7) = 4
      CMN_TWO(8) = 1
      CMN_TWO(9) = 2
      CMN_TWO(10) = 3
      CMN_TWO(11) = 4
      CMN_TWO(12) = 1
      CMN_TWO(13) = 2
      CMN_TWO(14) = 3
      CMN_TWO(15) = 4
      CMN_TWO(16) = 1
      A_IDUM = 3
      A_JDUM = 2
      A_NR = 1
      A_KEYWD = 2
      DO 104 IDX_K = 1, 2048
         A_Z(IDX_K) = 1
  104 CONTINUE
      A_Z(1) = 1
      A_Z(2) = 2
      A_Z(3) = 3
      A_Z(4) = 4
      A_Z(5) = 1
      A_Z(6) = 2
      A_Z(7) = 3
      A_Z(8) = 4
      A_Z(9) = 1
      A_Z(10) = 2
      A_Z(11) = 3
      A_Z(12) = 4
      A_Z(13) = 1
      A_Z(14) = 2
      A_Z(15) = 3
      A_Z(16) = 4
      A_Z(17) = 1
      A_Z(18) = 2
      A_Z(19) = 3
      A_Z(20) = 4
      A_Z(21) = 1
      A_Z(22) = 2
      A_Z(23) = 3
      A_Z(24) = 4
      A_Z(25) = 1
      A_Z(26) = 2
      A_Z(27) = 3
      A_Z(28) = 4
      A_Z(29) = 1
      A_Z(30) = 2
      A_Z(31) = 3
      A_Z(32) = 4
      A_NWDS = 2
      CALL SORT(A_IDUM, A_JDUM, A_NR, A_KEYWD, A_Z, A_NWDS)
      WRITE (6, 900) 1
      DO 105 IDX_K = 1, 2048
         IF (A_Z(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'Z', IDX_K, A_Z(IDX_K)
         END IF
  105 CONTINUE
      DO 106 IDX_K = 1, 2048
         IF (CMN_MACHIN(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'MACHIN', IDX_K, CMN_MACHIN(IDX_K)
         END IF
  106 CONTINUE
      DO 107 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  107 CONTINUE
      DO 108 IDX_K = 1, 2048
         IF (CMN_TWO(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'TWO', IDX_K, CMN_TWO(IDX_K)
         END IF
  108 CONTINUE
C     ---- CASE 2 ----
      DO 109 IDX_K = 1, 2048
         CMN_MACHIN(IDX_K) = 1
  109 CONTINUE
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
      DO 110 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 1
  110 CONTINUE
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
      DO 111 IDX_K = 1, 2048
         CMN_TWO(IDX_K) = 1
  111 CONTINUE
      CMN_TWO(1) = 1
      CMN_TWO(2) = 2
      CMN_TWO(3) = 3
      CMN_TWO(4) = 4
      CMN_TWO(5) = 1
      CMN_TWO(6) = 2
      CMN_TWO(7) = 3
      CMN_TWO(8) = 4
      CMN_TWO(9) = 1
      CMN_TWO(10) = 2
      CMN_TWO(11) = 3
      CMN_TWO(12) = 4
      CMN_TWO(13) = 1
      CMN_TWO(14) = 2
      CMN_TWO(15) = 3
      CMN_TWO(16) = 4
      A_IDUM = 1
      A_JDUM = 1
      A_NR = 1
      A_KEYWD = 1
      DO 112 IDX_K = 1, 2048
         A_Z(IDX_K) = 1
  112 CONTINUE
      A_Z(1) = 4
      A_Z(2) = 1
      A_Z(3) = 2
      A_Z(4) = 3
      A_Z(5) = 4
      A_Z(6) = 1
      A_Z(7) = 2
      A_Z(8) = 3
      A_Z(9) = 4
      A_Z(10) = 1
      A_Z(11) = 2
      A_Z(12) = 3
      A_Z(13) = 4
      A_Z(14) = 1
      A_Z(15) = 2
      A_Z(16) = 3
      A_Z(17) = 4
      A_Z(18) = 1
      A_Z(19) = 2
      A_Z(20) = 3
      A_Z(21) = 4
      A_Z(22) = 1
      A_Z(23) = 2
      A_Z(24) = 3
      A_Z(25) = 4
      A_Z(26) = 1
      A_Z(27) = 2
      A_Z(28) = 3
      A_Z(29) = 4
      A_Z(30) = 1
      A_Z(31) = 2
      A_Z(32) = 3
      A_NWDS = 1
      CALL SORT(A_IDUM, A_JDUM, A_NR, A_KEYWD, A_Z, A_NWDS)
      WRITE (6, 900) 2
      DO 113 IDX_K = 1, 2048
         IF (A_Z(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'Z', IDX_K, A_Z(IDX_K)
         END IF
  113 CONTINUE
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
      DO 116 IDX_K = 1, 2048
         IF (CMN_TWO(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'TWO', IDX_K, CMN_TWO(IDX_K)
         END IF
  116 CONTINUE
C     ---- CASE 3 ----
      DO 117 IDX_K = 1, 2048
         CMN_MACHIN(IDX_K) = 1
  117 CONTINUE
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
      DO 118 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 1
  118 CONTINUE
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
      DO 119 IDX_K = 1, 2048
         CMN_TWO(IDX_K) = 1
  119 CONTINUE
      CMN_TWO(1) = 4
      CMN_TWO(2) = 1
      CMN_TWO(3) = 2
      CMN_TWO(4) = 3
      CMN_TWO(5) = 4
      CMN_TWO(6) = 1
      CMN_TWO(7) = 2
      CMN_TWO(8) = 3
      CMN_TWO(9) = 4
      CMN_TWO(10) = 1
      CMN_TWO(11) = 2
      CMN_TWO(12) = 3
      CMN_TWO(13) = 4
      CMN_TWO(14) = 1
      CMN_TWO(15) = 2
      CMN_TWO(16) = 3
      A_IDUM = 4
      A_JDUM = 4
      A_NR = 4
      A_KEYWD = 1
      DO 120 IDX_K = 1, 2048
         A_Z(IDX_K) = 1
  120 CONTINUE
      A_Z(1) = 3
      A_Z(2) = 4
      A_Z(3) = 1
      A_Z(4) = 2
      A_Z(5) = 3
      A_Z(6) = 4
      A_Z(7) = 1
      A_Z(8) = 2
      A_Z(9) = 3
      A_Z(10) = 4
      A_Z(11) = 1
      A_Z(12) = 2
      A_Z(13) = 3
      A_Z(14) = 4
      A_Z(15) = 1
      A_Z(16) = 2
      A_Z(17) = 3
      A_Z(18) = 4
      A_Z(19) = 1
      A_Z(20) = 2
      A_Z(21) = 3
      A_Z(22) = 4
      A_Z(23) = 1
      A_Z(24) = 2
      A_Z(25) = 3
      A_Z(26) = 4
      A_Z(27) = 1
      A_Z(28) = 2
      A_Z(29) = 3
      A_Z(30) = 4
      A_Z(31) = 1
      A_Z(32) = 2
      A_NWDS = 1
      CALL SORT(A_IDUM, A_JDUM, A_NR, A_KEYWD, A_Z, A_NWDS)
      WRITE (6, 900) 3
      DO 121 IDX_K = 1, 2048
         IF (A_Z(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'Z', IDX_K, A_Z(IDX_K)
         END IF
  121 CONTINUE
      DO 122 IDX_K = 1, 2048
         IF (CMN_MACHIN(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'MACHIN', IDX_K, CMN_MACHIN(IDX_K)
         END IF
  122 CONTINUE
      DO 123 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  123 CONTINUE
      DO 124 IDX_K = 1, 2048
         IF (CMN_TWO(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'TWO', IDX_K, CMN_TWO(IDX_K)
         END IF
  124 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
