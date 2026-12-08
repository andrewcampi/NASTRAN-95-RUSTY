      PROGRAM SMCHDR
C     Auto-generated bit-exact parity driver for SMCHLP (Rusty Etch).
      INTEGER CMN_SFACT(2048)
      COMMON /SFACT/ CMN_SFACT
      INTEGER CMN_SMCOMX(2048)
      COMMON /SMCOMX/ CMN_SMCOMX
      INTEGER CMN_SMCOMY(2048)
      COMMON /SMCOMY/ CMN_SMCOMY
      INTEGER CMN_STURMX(2048)
      COMMON /STURMX/ CMN_STURMX
      INTEGER CMN_SYSTEM(2048)
      COMMON /SYSTEM/ CMN_SYSTEM
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_SFACT(IDX_K) = 0
  101 CONTINUE
      CMN_SFACT(1) = 2
      CMN_SFACT(2) = 3
      CMN_SFACT(3) = 4
      CMN_SFACT(4) = 1
      CMN_SFACT(5) = 2
      CMN_SFACT(6) = 3
      CMN_SFACT(7) = 4
      CMN_SFACT(8) = 1
      CMN_SFACT(9) = 2
      CMN_SFACT(10) = 3
      CMN_SFACT(11) = 4
      CMN_SFACT(12) = 1
      CMN_SFACT(13) = 2
      CMN_SFACT(14) = 3
      CMN_SFACT(15) = 4
      CMN_SFACT(16) = 1
      DO 102 IDX_K = 1, 2048
         CMN_SMCOMX(IDX_K) = 0
  102 CONTINUE
      CMN_SMCOMX(1) = 2
      CMN_SMCOMX(2) = 3
      CMN_SMCOMX(3) = 4
      CMN_SMCOMX(4) = 1
      CMN_SMCOMX(5) = 2
      CMN_SMCOMX(6) = 3
      CMN_SMCOMX(7) = 4
      CMN_SMCOMX(8) = 1
      CMN_SMCOMX(9) = 2
      CMN_SMCOMX(10) = 3
      CMN_SMCOMX(11) = 4
      CMN_SMCOMX(12) = 1
      CMN_SMCOMX(13) = 2
      CMN_SMCOMX(14) = 3
      CMN_SMCOMX(15) = 4
      CMN_SMCOMX(16) = 1
      DO 103 IDX_K = 1, 2048
         CMN_SMCOMY(IDX_K) = 0
  103 CONTINUE
      CMN_SMCOMY(1) = 2
      CMN_SMCOMY(2) = 3
      CMN_SMCOMY(3) = 4
      CMN_SMCOMY(4) = 1
      CMN_SMCOMY(5) = 2
      CMN_SMCOMY(6) = 3
      CMN_SMCOMY(7) = 4
      CMN_SMCOMY(8) = 1
      CMN_SMCOMY(9) = 2
      CMN_SMCOMY(10) = 3
      CMN_SMCOMY(11) = 4
      CMN_SMCOMY(12) = 1
      CMN_SMCOMY(13) = 2
      CMN_SMCOMY(14) = 3
      CMN_SMCOMY(15) = 4
      CMN_SMCOMY(16) = 1
      DO 104 IDX_K = 1, 2048
         CMN_STURMX(IDX_K) = 0
  104 CONTINUE
      CMN_STURMX(1) = 2
      CMN_STURMX(2) = 3
      CMN_STURMX(3) = 4
      CMN_STURMX(4) = 1
      CMN_STURMX(5) = 2
      CMN_STURMX(6) = 3
      CMN_STURMX(7) = 4
      CMN_STURMX(8) = 1
      CMN_STURMX(9) = 2
      CMN_STURMX(10) = 3
      CMN_STURMX(11) = 4
      CMN_STURMX(12) = 1
      CMN_STURMX(13) = 2
      CMN_STURMX(14) = 3
      CMN_STURMX(15) = 4
      CMN_STURMX(16) = 1
      DO 105 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  105 CONTINUE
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
      CALL SMCHLP
      WRITE (6, 900) 1
      DO 106 IDX_K = 1, 2048
         IF (CMN_SFACT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SFACT', IDX_K, CMN_SFACT(IDX_K)
         END IF
  106 CONTINUE
      DO 107 IDX_K = 1, 2048
         IF (CMN_SMCOMX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SMCOMX', IDX_K, CMN_SMCOMX(IDX_K)
         END IF
  107 CONTINUE
      DO 108 IDX_K = 1, 2048
         IF (CMN_SMCOMY(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SMCOMY', IDX_K, CMN_SMCOMY(IDX_K)
         END IF
  108 CONTINUE
      DO 109 IDX_K = 1, 2048
         IF (CMN_STURMX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'STURMX', IDX_K, CMN_STURMX(IDX_K)
         END IF
  109 CONTINUE
      DO 110 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  110 CONTINUE
C     ---- CASE 2 ----
      DO 111 IDX_K = 1, 2048
         CMN_SFACT(IDX_K) = 0
  111 CONTINUE
      CMN_SFACT(1) = 1
      CMN_SFACT(2) = 2
      CMN_SFACT(3) = 3
      CMN_SFACT(4) = 4
      CMN_SFACT(5) = 1
      CMN_SFACT(6) = 2
      CMN_SFACT(7) = 3
      CMN_SFACT(8) = 4
      CMN_SFACT(9) = 1
      CMN_SFACT(10) = 2
      CMN_SFACT(11) = 3
      CMN_SFACT(12) = 4
      CMN_SFACT(13) = 1
      CMN_SFACT(14) = 2
      CMN_SFACT(15) = 3
      CMN_SFACT(16) = 4
      DO 112 IDX_K = 1, 2048
         CMN_SMCOMX(IDX_K) = 0
  112 CONTINUE
      CMN_SMCOMX(1) = 1
      CMN_SMCOMX(2) = 2
      CMN_SMCOMX(3) = 3
      CMN_SMCOMX(4) = 4
      CMN_SMCOMX(5) = 1
      CMN_SMCOMX(6) = 2
      CMN_SMCOMX(7) = 3
      CMN_SMCOMX(8) = 4
      CMN_SMCOMX(9) = 1
      CMN_SMCOMX(10) = 2
      CMN_SMCOMX(11) = 3
      CMN_SMCOMX(12) = 4
      CMN_SMCOMX(13) = 1
      CMN_SMCOMX(14) = 2
      CMN_SMCOMX(15) = 3
      CMN_SMCOMX(16) = 4
      DO 113 IDX_K = 1, 2048
         CMN_SMCOMY(IDX_K) = 0
  113 CONTINUE
      CMN_SMCOMY(1) = 1
      CMN_SMCOMY(2) = 2
      CMN_SMCOMY(3) = 3
      CMN_SMCOMY(4) = 4
      CMN_SMCOMY(5) = 1
      CMN_SMCOMY(6) = 2
      CMN_SMCOMY(7) = 3
      CMN_SMCOMY(8) = 4
      CMN_SMCOMY(9) = 1
      CMN_SMCOMY(10) = 2
      CMN_SMCOMY(11) = 3
      CMN_SMCOMY(12) = 4
      CMN_SMCOMY(13) = 1
      CMN_SMCOMY(14) = 2
      CMN_SMCOMY(15) = 3
      CMN_SMCOMY(16) = 4
      DO 114 IDX_K = 1, 2048
         CMN_STURMX(IDX_K) = 0
  114 CONTINUE
      CMN_STURMX(1) = 1
      CMN_STURMX(2) = 2
      CMN_STURMX(3) = 3
      CMN_STURMX(4) = 4
      CMN_STURMX(5) = 1
      CMN_STURMX(6) = 2
      CMN_STURMX(7) = 3
      CMN_STURMX(8) = 4
      CMN_STURMX(9) = 1
      CMN_STURMX(10) = 2
      CMN_STURMX(11) = 3
      CMN_STURMX(12) = 4
      CMN_STURMX(13) = 1
      CMN_STURMX(14) = 2
      CMN_STURMX(15) = 3
      CMN_STURMX(16) = 4
      DO 115 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  115 CONTINUE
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
      CALL SMCHLP
      WRITE (6, 900) 2
      DO 116 IDX_K = 1, 2048
         IF (CMN_SFACT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SFACT', IDX_K, CMN_SFACT(IDX_K)
         END IF
  116 CONTINUE
      DO 117 IDX_K = 1, 2048
         IF (CMN_SMCOMX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SMCOMX', IDX_K, CMN_SMCOMX(IDX_K)
         END IF
  117 CONTINUE
      DO 118 IDX_K = 1, 2048
         IF (CMN_SMCOMY(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SMCOMY', IDX_K, CMN_SMCOMY(IDX_K)
         END IF
  118 CONTINUE
      DO 119 IDX_K = 1, 2048
         IF (CMN_STURMX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'STURMX', IDX_K, CMN_STURMX(IDX_K)
         END IF
  119 CONTINUE
      DO 120 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  120 CONTINUE
C     ---- CASE 3 ----
      DO 121 IDX_K = 1, 2048
         CMN_SFACT(IDX_K) = 0
  121 CONTINUE
      CMN_SFACT(1) = 4
      CMN_SFACT(2) = 1
      CMN_SFACT(3) = 2
      CMN_SFACT(4) = 3
      CMN_SFACT(5) = 4
      CMN_SFACT(6) = 1
      CMN_SFACT(7) = 2
      CMN_SFACT(8) = 3
      CMN_SFACT(9) = 4
      CMN_SFACT(10) = 1
      CMN_SFACT(11) = 2
      CMN_SFACT(12) = 3
      CMN_SFACT(13) = 4
      CMN_SFACT(14) = 1
      CMN_SFACT(15) = 2
      CMN_SFACT(16) = 3
      DO 122 IDX_K = 1, 2048
         CMN_SMCOMX(IDX_K) = 0
  122 CONTINUE
      CMN_SMCOMX(1) = 4
      CMN_SMCOMX(2) = 1
      CMN_SMCOMX(3) = 2
      CMN_SMCOMX(4) = 3
      CMN_SMCOMX(5) = 4
      CMN_SMCOMX(6) = 1
      CMN_SMCOMX(7) = 2
      CMN_SMCOMX(8) = 3
      CMN_SMCOMX(9) = 4
      CMN_SMCOMX(10) = 1
      CMN_SMCOMX(11) = 2
      CMN_SMCOMX(12) = 3
      CMN_SMCOMX(13) = 4
      CMN_SMCOMX(14) = 1
      CMN_SMCOMX(15) = 2
      CMN_SMCOMX(16) = 3
      DO 123 IDX_K = 1, 2048
         CMN_SMCOMY(IDX_K) = 0
  123 CONTINUE
      CMN_SMCOMY(1) = 4
      CMN_SMCOMY(2) = 1
      CMN_SMCOMY(3) = 2
      CMN_SMCOMY(4) = 3
      CMN_SMCOMY(5) = 4
      CMN_SMCOMY(6) = 1
      CMN_SMCOMY(7) = 2
      CMN_SMCOMY(8) = 3
      CMN_SMCOMY(9) = 4
      CMN_SMCOMY(10) = 1
      CMN_SMCOMY(11) = 2
      CMN_SMCOMY(12) = 3
      CMN_SMCOMY(13) = 4
      CMN_SMCOMY(14) = 1
      CMN_SMCOMY(15) = 2
      CMN_SMCOMY(16) = 3
      DO 124 IDX_K = 1, 2048
         CMN_STURMX(IDX_K) = 0
  124 CONTINUE
      CMN_STURMX(1) = 4
      CMN_STURMX(2) = 1
      CMN_STURMX(3) = 2
      CMN_STURMX(4) = 3
      CMN_STURMX(5) = 4
      CMN_STURMX(6) = 1
      CMN_STURMX(7) = 2
      CMN_STURMX(8) = 3
      CMN_STURMX(9) = 4
      CMN_STURMX(10) = 1
      CMN_STURMX(11) = 2
      CMN_STURMX(12) = 3
      CMN_STURMX(13) = 4
      CMN_STURMX(14) = 1
      CMN_STURMX(15) = 2
      CMN_STURMX(16) = 3
      DO 125 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  125 CONTINUE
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
      CALL SMCHLP
      WRITE (6, 900) 3
      DO 126 IDX_K = 1, 2048
         IF (CMN_SFACT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SFACT', IDX_K, CMN_SFACT(IDX_K)
         END IF
  126 CONTINUE
      DO 127 IDX_K = 1, 2048
         IF (CMN_SMCOMX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SMCOMX', IDX_K, CMN_SMCOMX(IDX_K)
         END IF
  127 CONTINUE
      DO 128 IDX_K = 1, 2048
         IF (CMN_SMCOMY(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SMCOMY', IDX_K, CMN_SMCOMY(IDX_K)
         END IF
  128 CONTINUE
      DO 129 IDX_K = 1, 2048
         IF (CMN_STURMX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'STURMX', IDX_K, CMN_STURMX(IDX_K)
         END IF
  129 CONTINUE
      DO 130 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  130 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
